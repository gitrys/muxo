//! The user's servers (Inventar 10, D50): a list to wake by Wake on LAN, to watch whether they are
//! online, and to suspend by SSH (D51). In the `servers` table; without a database (D16) in memory
//! only. The SSH key of a server is in the system keyring (`ssh`), never here.

pub mod monitor;
pub mod ssh;
pub mod wol;

use std::net::Ipv4Addr;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use rusqlite::params;
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::AppError;
use crate::db::{Db, TableMigrations};

pub const MIGRATIONS: TableMigrations = TableMigrations {
    table: "servers",
    steps: &[
        "CREATE TABLE servers (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        name TEXT NOT NULL,
        address TEXT NOT NULL,
        mac TEXT NOT NULL,
        broadcast TEXT NOT NULL,
        wol_port INTEGER NOT NULL,
        check_port INTEGER NOT NULL,
        position INTEGER NOT NULL
    );",
        // D51: suspend by SSH. `host_key` is the server's key as first seen (OpenSSH format);
        // `ssh_set_up_at` is set once Muxo's key is on the server.
        "ALTER TABLE servers ADD COLUMN ssh_user TEXT NOT NULL DEFAULT '';
         ALTER TABLE servers ADD COLUMN ssh_port INTEGER NOT NULL DEFAULT 22;
         ALTER TABLE servers ADD COLUMN suspend_via TEXT NOT NULL DEFAULT 'polkit';
         ALTER TABLE servers ADD COLUMN host_key TEXT;
         ALTER TABLE servers ADD COLUMN ssh_set_up_at INTEGER;",
        // D51: whether a suspend from Muxo showed that the server lets the user suspend.
        "ALTER TABLE servers ADD COLUMN suspend_permission TEXT NOT NULL DEFAULT 'unknown';",
        // D165: times the server is not put to sleep after the jobs, as JSON ([`KeepOnTime`]).
        "ALTER TABLE servers ADD COLUMN keep_on TEXT NOT NULL DEFAULT '[]';",
    ],
};

/// Whether the server lets the SSH user suspend without a password (polkit or sudoers rule,
/// D51). Only a suspend from Muxo can tell: the key may run nothing else.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum SuspendPermission {
    /// No suspend from Muxo since the setup.
    #[default]
    Unknown,
    /// A suspend went through (or the server fell asleep before it answered).
    Ok,
    /// The server refused: the polkit or sudoers rule is missing.
    Missing,
}

impl SuspendPermission {
    fn key(self) -> &'static str {
        match self {
            SuspendPermission::Unknown => "unknown",
            SuspendPermission::Ok => "ok",
            SuspendPermission::Missing => "missing",
        }
    }

    fn from_key(key: &str) -> SuspendPermission {
        match key {
            "ok" => SuspendPermission::Ok,
            "missing" => SuspendPermission::Missing,
            _ => SuspendPermission::Unknown,
        }
    }
}

/// Longest name of a server, in characters.
pub const MAX_NAME_CHARS: usize = 100;
/// Longest host name (RFC 1035: 253 characters).
const MAX_ADDRESS_CHARS: usize = 253;
/// Longest SSH user name; Linux allows 32 characters.
const MAX_USER_CHARS: usize = 32;

/// Keep-on times a server may have (D165).
pub const MAX_KEEP_ON_TIMES: usize = 20;

/// Minutes in a day: a keep-on time starts and ends below this.
const MINUTES_PER_DAY: u16 = 24 * 60;

const DAY_NAMES: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

/// A time in which Muxo does not put the server to sleep after the jobs (D165), e.g. while its
/// backup runs: on the given days from `from` to `to`, in the local time of this PC. A `to` before
/// `from` runs past midnight into the next day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct KeepOnTime {
    /// 1 = Monday … 7 = Sunday, each once, in order once checked.
    pub days: Vec<u8>,
    /// Minutes after midnight.
    pub from: u16,
    /// Minutes after midnight; the minute itself no longer counts.
    pub to: u16,
}

impl KeepOnTime {
    /// Sorts the days and drops doubles; refuses what cannot be meant.
    fn checked(&self) -> Result<KeepOnTime, String> {
        let mut days = self.days.clone();
        days.sort_unstable();
        days.dedup();
        if days.is_empty() {
            return Err("A keep-on time needs at least one day.".to_owned());
        }
        if days.iter().any(|day| !(1..=7).contains(day)) {
            return Err("A keep-on time has a day that is not Monday to Sunday.".to_owned());
        }
        if self.from >= MINUTES_PER_DAY || self.to >= MINUTES_PER_DAY {
            return Err("A keep-on time must be between 00:00 and 23:59.".to_owned());
        }
        if self.from == self.to {
            return Err(format!(
                "The keep-on time {} starts and ends at the same minute.",
                clock(self.from)
            ));
        }
        Ok(KeepOnTime {
            days,
            from: self.from,
            to: self.to,
        })
    }

    /// Whether `minute` (after midnight) on `weekday` (1 = Monday) lies in this time. The part of
    /// a time past midnight belongs to the day after each of its days, Sunday to Monday too.
    pub fn covers(&self, weekday: u8, minute: u16) -> bool {
        if self.from < self.to {
            return self.days.contains(&weekday) && (self.from..self.to).contains(&minute);
        }
        let previous = if weekday == 1 { 7 } else { weekday - 1 };
        (self.days.contains(&weekday) && minute >= self.from)
            || (self.days.contains(&previous) && minute < self.to)
    }

    /// E.g. "Mon 02:00–06:00" or "Mon, Thu 23:00–01:00".
    pub fn label(&self) -> String {
        let days: Vec<&str> = self
            .days
            .iter()
            .filter_map(|day| DAY_NAMES.get(usize::from(*day).wrapping_sub(1)).copied())
            .collect();
        format!(
            "{} {}–{}",
            days.join(", "),
            clock(self.from),
            clock(self.to)
        )
    }
}

/// "02:05" for 125 minutes after midnight.
fn clock(minutes: u16) -> String {
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}
/// Where a magic packet usually goes: the whole local network (the settings start with it).
const DEFAULT_BROADCAST: &str = "255.255.255.255";

/// How `systemctl suspend` gets the right to suspend on the server (D51).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum SuspendVia {
    /// A polkit rule allows the user `org.freedesktop.login1.suspend`: no sudo.
    #[default]
    Polkit,
    /// A sudoers rule allows the user only this command without a password.
    Sudo,
}

impl SuspendVia {
    fn key(self) -> &'static str {
        match self {
            SuspendVia::Polkit => "polkit",
            SuspendVia::Sudo => "sudo",
        }
    }

    fn from_key(key: &str) -> Option<SuspendVia> {
        match key {
            "polkit" => Some(SuspendVia::Polkit),
            "sudo" => Some(SuspendVia::Sudo),
            _ => None,
        }
    }

    /// The only command Muxo's key may run on the server (`command=` in authorized_keys).
    pub fn command(self) -> &'static str {
        match self {
            SuspendVia::Polkit => "systemctl suspend",
            SuspendVia::Sudo => "sudo -n systemctl suspend",
        }
    }
}

/// A saved server, as checked when it was saved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Server {
    pub id: u32,
    pub name: String,
    /// Host name or IP address, for the online check and SSH.
    pub address: String,
    /// "AA:BB:CC:DD:EE:FF".
    pub mac: String,
    /// IPv4 address the magic packet is sent to.
    pub broadcast: String,
    pub wol_port: u16,
    /// The TCP port whose answer counts as "online".
    pub check_port: u16,
    /// The user Muxo's key is set up for; "" while suspend is not wanted.
    pub ssh_user: String,
    pub ssh_port: u16,
    pub suspend_via: SuspendVia,
    /// Muxo's key is on the server and in the keyring: it can log in.
    pub ssh_ready: bool,
    /// Whether the server lets the user suspend; known only after a suspend from Muxo.
    pub suspend_permission: SuspendPermission,
    /// Times Muxo does not put it to sleep after the jobs (D165).
    pub keep_on: Vec<KeepOnTime>,
    /// The server's host key as first seen, in OpenSSH format; a different one is refused.
    #[serde(skip)]
    pub host_key: Option<String>,
}

impl Server {
    /// The keep-on time `minute` (after midnight) on `weekday` (1 = Monday) lies in, if any (D165).
    pub fn keep_on_at(&self, weekday: u8, minute: u16) -> Option<&KeepOnTime> {
        self.keep_on
            .iter()
            .find(|time| time.covers(weekday, minute))
    }

    /// The fields that, when changed, make the setup void: another host, user or command.
    fn ssh_target(&self) -> (&str, &str, u16, SuspendVia) {
        (
            &self.address,
            &self.ssh_user,
            self.ssh_port,
            self.suspend_via,
        )
    }
}

/// A server as the settings send it; not trusted until [`ServerInput::check`].
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ServerInput {
    pub name: String,
    pub address: String,
    pub mac: String,
    pub broadcast: String,
    pub wol_port: u16,
    pub check_port: u16,
    pub ssh_user: String,
    pub ssh_port: u16,
    pub suspend_via: SuspendVia,
    /// Times Muxo does not put it to sleep after the jobs (D165).
    pub keep_on: Vec<KeepOnTime>,
}

impl ServerInput {
    /// What the form "New server" starts with (D50, D87): the whole local network for the magic
    /// packet, its usual port 9, SSH on 22 (also the port whose answer counts as online), polkit.
    /// Name, address and MAC are the user's.
    pub fn new_server() -> ServerInput {
        ServerInput {
            name: String::new(),
            address: String::new(),
            mac: String::new(),
            broadcast: DEFAULT_BROADCAST.to_owned(),
            wol_port: 9,
            check_port: 22,
            ssh_user: String::new(),
            ssh_port: 22,
            suspend_via: SuspendVia::default(),
            keep_on: Vec::new(),
        }
    }

    /// Trims, checks and normalises every field; the message names what is wrong. The same
    /// rules apply when the table is read (a hand-edited row does not reach the window).
    pub fn check(&self, id: u32) -> Result<Server, AppError> {
        let invalid = |message: String| Err(AppError::InvalidInput(message));
        let name = self.name.trim();
        if name.is_empty() || name.chars().count() > MAX_NAME_CHARS {
            return invalid(format!(
                "A server needs a name of 1 to {MAX_NAME_CHARS} characters."
            ));
        }
        let address = self.address.trim();
        if address.is_empty()
            || address.chars().count() > MAX_ADDRESS_CHARS
            || address.chars().any(char::is_whitespace)
        {
            return invalid(format!("\"{address}\" is not a host name or IP address."));
        }
        let Some(mac) = normalise_mac(&self.mac) else {
            return invalid(format!(
                "\"{}\" is not a MAC address. Write it as AA:BB:CC:DD:EE:FF.",
                self.mac.trim()
            ));
        };
        let broadcast = self.broadcast.trim();
        if broadcast.parse::<Ipv4Addr>().is_err() {
            return invalid(format!(
                "\"{broadcast}\" is not an IPv4 address (usually {DEFAULT_BROADCAST})."
            ));
        }
        let ssh_user = self.ssh_user.trim();
        if !valid_user(ssh_user) {
            return invalid(format!(
                "\"{ssh_user}\" is not a user name. Use letters, digits, '_', '-' and '.', \
                 at most {MAX_USER_CHARS}."
            ));
        }
        for (label, port) in [
            ("Wake-on-LAN port", self.wol_port),
            ("Check port", self.check_port),
            ("SSH port", self.ssh_port),
        ] {
            if port == 0 {
                return invalid(format!("The {label} must be between 1 and 65535."));
            }
        }
        if self.keep_on.len() > MAX_KEEP_ON_TIMES {
            return invalid(format!(
                "A server can have at most {MAX_KEEP_ON_TIMES} keep-on times."
            ));
        }
        let keep_on = self
            .keep_on
            .iter()
            .map(KeepOnTime::checked)
            .collect::<Result<Vec<_>, _>>()
            .map_err(AppError::InvalidInput)?;
        Ok(Server {
            id,
            name: name.to_owned(),
            address: address.to_owned(),
            mac,
            broadcast: broadcast.to_owned(),
            wol_port: self.wol_port,
            check_port: self.check_port,
            ssh_user: ssh_user.to_owned(),
            ssh_port: self.ssh_port,
            suspend_via: self.suspend_via,
            ssh_ready: false,
            suspend_permission: SuspendPermission::Unknown,
            keep_on,
            host_key: None,
        })
    }
}

/// The keep-on times as stored in the table.
fn keep_on_json(times: &[KeepOnTime]) -> rusqlite::Result<String> {
    serde_json::to_string(times).map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))
}

/// An SSH user name, or "" (no suspend). It goes into the shell commands of the guide and into
/// polkit and sudoers rules, so only the characters user names have.
fn valid_user(user: &str) -> bool {
    user.chars().count() <= MAX_USER_CHARS
        && !user.starts_with('-')
        && user
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
}

/// "aa-bb-cc-dd-ee-ff", "AA:BB:…" or "aabbccddeeff" as "AA:BB:CC:DD:EE:FF"; `None` otherwise.
pub fn normalise_mac(input: &str) -> Option<String> {
    let text = input.trim();
    let hex: String = text.chars().filter(|c| *c != ':' && *c != '-').collect();
    let separators = text.len() - hex.len();
    if hex.len() != 12 || !(separators == 0 || separators == 5) {
        return None;
    }
    if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let upper = hex.to_ascii_uppercase();
    let pairs: Vec<&str> = (0..6).filter_map(|i| upper.get(i * 2..i * 2 + 2)).collect();
    Some(pairs.join(":"))
}

#[derive(Debug, Default)]
pub struct Servers {
    db: Option<Arc<Db>>,
    list: Vec<Server>,
}

pub type SharedServers = Arc<Mutex<Servers>>;

/// The servers behind their lock; a panic while it was held leaves a usable list.
pub fn lock(servers: &Mutex<Servers>) -> MutexGuard<'_, Servers> {
    servers.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A row as read, before its check: id, fields, host key, set up, suspend permission.
type Row = (u32, ServerInput, Option<String>, bool, SuspendPermission);

impl Servers {
    /// Servers that are not saved (no database).
    pub fn in_memory() -> Servers {
        Servers::default()
    }

    /// Reads the table. A row that does not pass the checks of [`ServerInput::check`] is left
    /// out with a log line rather than shown with values that cannot work.
    pub fn load(db: Arc<Db>) -> Result<Servers, AppError> {
        let rows: Vec<Row> = db.read(|c| {
            let mut statement = c.prepare(
                "SELECT id, name, address, mac, broadcast, wol_port, check_port, ssh_user,
                 ssh_port, suspend_via, host_key, ssh_set_up_at, suspend_permission, keep_on
                 FROM servers
                 ORDER BY position, id",
            )?;
            statement
                .query_map([], |r| {
                    let port = |i: usize| -> rusqlite::Result<u16> {
                        Ok(u16::try_from(r.get::<_, i64>(i)?).unwrap_or(0))
                    };
                    let via: String = r.get(9)?;
                    let keep_on: String = r.get(13)?;
                    Ok((
                        r.get::<_, u32>(0)?,
                        ServerInput {
                            name: r.get(1)?,
                            address: r.get(2)?,
                            mac: r.get(3)?,
                            broadcast: r.get(4)?,
                            wol_port: port(5)?,
                            check_port: port(6)?,
                            ssh_user: r.get(7)?,
                            ssh_port: port(8)?,
                            // An unknown way (a newer Muxo) falls back to the default; the
                            // command on the server does not change by that.
                            suspend_via: SuspendVia::from_key(&via).unwrap_or_default(),
                            // Unreadable JSON (a hand edit) counts as no keep-on times.
                            keep_on: serde_json::from_str(&keep_on).unwrap_or_default(),
                        },
                        r.get::<_, Option<String>>(10)?,
                        r.get::<_, Option<i64>>(11)?.is_some(),
                        SuspendPermission::from_key(&r.get::<_, String>(12)?),
                    ))
                })?
                .collect::<rusqlite::Result<Vec<_>>>()
        })?;
        let list = rows
            .into_iter()
            .filter_map(
                |(id, input, host_key, ssh_ready, permission)| match input.check(id) {
                    Ok(server) => Some(Server {
                        host_key,
                        ssh_ready,
                        suspend_permission: permission,
                        ..server
                    }),
                    Err(e) => {
                        log::warn!("Server {id} in the database is left out: {e}");
                        None
                    }
                },
            )
            .collect();
        Ok(Servers { db: Some(db), list })
    }

    /// In the order they were added.
    pub fn list(&self) -> &[Server] {
        &self.list
    }

    pub fn get(&self, id: u32) -> Result<&Server, AppError> {
        self.list
            .iter()
            .find(|s| s.id == id)
            .ok_or_else(|| AppError::InvalidState("This server no longer exists.".to_owned()))
    }

    /// Adds a server as the last one; the input comes from the window and is not trusted.
    pub fn add(&mut self, input: &ServerInput) -> Result<Server, AppError> {
        let checked = input.check(0)?;
        let position = i64::try_from(self.list.len()).unwrap_or(i64::MAX);
        let id = match &self.db {
            Some(db) => {
                let id = db.write(|t| {
                    t.execute(
                        "INSERT INTO servers
                         (name, address, mac, broadcast, wol_port, check_port, ssh_user, ssh_port,
                          suspend_via, position, keep_on)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                        params![
                            checked.name,
                            checked.address,
                            checked.mac,
                            checked.broadcast,
                            checked.wol_port,
                            checked.check_port,
                            checked.ssh_user,
                            checked.ssh_port,
                            checked.suspend_via.key(),
                            position,
                            keep_on_json(&checked.keep_on)?
                        ],
                    )?;
                    Ok(t.last_insert_rowid())
                })?;
                u32::try_from(id)
                    .map_err(|_| AppError::Internal(format!("Server id {id} is too large.")))?
            }
            None => self.list.iter().map(|s| s.id).max().unwrap_or(0) + 1,
        };
        let server = Server { id, ..checked };
        self.list.push(server.clone());
        Ok(server)
    }

    /// Replaces every field of server `id`; the input comes from the window and is not trusted.
    /// A changed address, SSH user, SSH port or way to suspend voids the SSH setup (the host key
    /// and the command on the server no longer fit): `ssh_ready` turns false, and the caller
    /// forgets the key in the keyring.
    pub fn update(&mut self, id: u32, input: &ServerInput) -> Result<Server, AppError> {
        let checked = input.check(id)?;
        let index = self.index(id)?;
        let old = self.get(id)?;
        let server = if old.ssh_target() == checked.ssh_target() {
            Server {
                ssh_ready: old.ssh_ready,
                suspend_permission: old.suspend_permission,
                host_key: old.host_key.clone(),
                ..checked
            }
        } else {
            checked
        };
        if let Some(db) = &self.db {
            db.write(|t| {
                t.execute(
                    "UPDATE servers SET name = ?2, address = ?3, mac = ?4, broadcast = ?5,
                     wol_port = ?6, check_port = ?7, ssh_user = ?8, ssh_port = ?9,
                     suspend_via = ?10, host_key = ?11,
                     ssh_set_up_at = CASE WHEN ?12 THEN ssh_set_up_at ELSE NULL END,
                     suspend_permission = ?13, keep_on = ?14
                     WHERE id = ?1",
                    params![
                        id,
                        server.name,
                        server.address,
                        server.mac,
                        server.broadcast,
                        server.wol_port,
                        server.check_port,
                        server.ssh_user,
                        server.ssh_port,
                        server.suspend_via.key(),
                        server.host_key,
                        server.ssh_ready,
                        server.suspend_permission.key(),
                        keep_on_json(&server.keep_on)?
                    ],
                )
            })?;
        }
        if let Some(entry) = self.list.get_mut(index) {
            *entry = server.clone();
        }
        Ok(server)
    }

    /// Takes the server out of the list.
    pub fn remove(&mut self, id: u32) -> Result<(), AppError> {
        let index = self.index(id)?;
        let mut left = self.list.clone();
        left.remove(index);
        if let Some(db) = &self.db {
            db.write(|t| {
                t.execute("DELETE FROM servers WHERE id = ?1", [id])?;
                for (position, server) in left.iter().enumerate() {
                    t.execute(
                        "UPDATE servers SET position = ?2 WHERE id = ?1",
                        params![server.id, i64::try_from(position).unwrap_or(i64::MAX)],
                    )?;
                }
                Ok(())
            })?;
        }
        self.list = left;
        Ok(())
    }

    /// Remembers the host key the server showed the first time (trust on first use, D51).
    pub fn set_host_key(&mut self, id: u32, host_key: &str) -> Result<(), AppError> {
        let index = self.index(id)?;
        if let Some(db) = &self.db {
            db.write(|t| {
                t.execute(
                    "UPDATE servers SET host_key = ?2 WHERE id = ?1",
                    params![id, host_key],
                )
            })?;
        }
        if let Some(server) = self.list.get_mut(index) {
            server.host_key = Some(host_key.to_owned());
        }
        Ok(())
    }

    /// Remembers what a suspend from Muxo showed about the server's permission (D51).
    pub fn set_suspend_permission(
        &mut self,
        id: u32,
        permission: SuspendPermission,
    ) -> Result<(), AppError> {
        let index = self.index(id)?;
        if let Some(db) = &self.db {
            db.write(|t| {
                t.execute(
                    "UPDATE servers SET suspend_permission = ?2 WHERE id = ?1",
                    params![id, permission.key()],
                )
            })?;
        }
        if let Some(server) = self.list.get_mut(index) {
            server.suspend_permission = permission;
        }
        Ok(())
    }

    /// Marks Muxo's key as set up on the server, or (`false`) forgets the setup, the host key and
    /// what is known about the permission.
    pub fn set_ssh_ready(&mut self, id: u32, ready: bool) -> Result<(), AppError> {
        let index = self.index(id)?;
        if let Some(db) = &self.db {
            db.write(|t| {
                if ready {
                    t.execute(
                        "UPDATE servers SET ssh_set_up_at = CAST(strftime('%s', 'now') AS INTEGER)
                         WHERE id = ?1",
                        [id],
                    )
                } else {
                    t.execute(
                        "UPDATE servers SET ssh_set_up_at = NULL, host_key = NULL,
                         suspend_permission = 'unknown' WHERE id = ?1",
                        [id],
                    )
                }
            })?;
        }
        if let Some(server) = self.list.get_mut(index) {
            server.ssh_ready = ready;
            if !ready {
                server.host_key = None;
                server.suspend_permission = SuspendPermission::Unknown;
            }
        }
        Ok(())
    }

    fn index(&self, id: u32) -> Result<usize, AppError> {
        self.list
            .iter()
            .position(|s| s.id == id)
            .ok_or_else(|| AppError::InvalidState("This server no longer exists.".to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mac_addresses_in_the_usual_spellings() {
        let expected = Some("AA:BB:CC:01:02:03".to_owned());
        assert_eq!(normalise_mac("aa:bb:cc:01:02:03"), expected);
        assert_eq!(normalise_mac(" AA-BB-CC-01-02-03 "), expected);
        assert_eq!(normalise_mac("aabbcc010203"), expected);
        assert_eq!(normalise_mac("aa:bb:cc:01:02"), None);
        assert_eq!(normalise_mac("aa:bb:cc:01:02:0g"), None);
        assert_eq!(normalise_mac("aa:bbcc:01:02:03"), None);
    }

    #[test]
    fn user_names_that_fit_into_rules_and_commands() {
        assert!(valid_user(""));
        assert!(valid_user("media_user-1.x"));
        assert!(!valid_user("-o"));
        assert!(!valid_user("a b"));
        assert!(!valid_user("root;reboot"));
        assert!(!valid_user(&"a".repeat(33)));
    }

    /// The form "New server" starts with values the check takes (D87): only name, address and
    /// MAC are left to the user.
    #[test]
    fn a_new_server_needs_only_name_address_and_mac() {
        let start = ServerInput::new_server();
        assert!(start.check(1).is_err(), "no name yet");
        let filled = ServerInput {
            name: "NAS".to_owned(),
            address: "nas.local".to_owned(),
            mac: "aa:bb:cc:01:02:03".to_owned(),
            ..start
        };
        let server = filled.check(1).unwrap();
        assert_eq!(server.broadcast, DEFAULT_BROADCAST);
        assert_eq!(
            (server.wol_port, server.check_port, server.ssh_port),
            (9, 22, 22)
        );
        assert_eq!(server.suspend_via, SuspendVia::Polkit);
    }
}
