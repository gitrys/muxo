//! The user's servers (Inventar 10, D50): a list to wake by Wake on LAN and to watch whether they are
//! online. In the `servers` table; without a database (D16) in memory only. Suspending by SSH
//! follows in plan 2b.

pub mod monitor;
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
    steps: &["CREATE TABLE servers (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        name TEXT NOT NULL,
        address TEXT NOT NULL,
        mac TEXT NOT NULL,
        broadcast TEXT NOT NULL,
        wol_port INTEGER NOT NULL,
        check_port INTEGER NOT NULL,
        position INTEGER NOT NULL
    );"],
};

/// Longest name of a server, in characters.
pub const MAX_NAME_CHARS: usize = 100;
/// Longest host name (RFC 1035: 253 characters).
const MAX_ADDRESS_CHARS: usize = 253;
/// Where a magic packet usually goes: the whole local network (the settings start with it).
const DEFAULT_BROADCAST: &str = "255.255.255.255";

/// A saved server, as checked when it was saved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Server {
    pub id: u32,
    pub name: String,
    /// Host name or IP address, for the online check.
    pub address: String,
    /// "AA:BB:CC:DD:EE:FF".
    pub mac: String,
    /// IPv4 address the magic packet is sent to.
    pub broadcast: String,
    pub wol_port: u16,
    /// The TCP port whose answer counts as "online".
    pub check_port: u16,
}

/// A server as the settings send it; not trusted until [`ServerInput::check`].
#[derive(Debug, Clone, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ServerInput {
    pub name: String,
    pub address: String,
    pub mac: String,
    pub broadcast: String,
    pub wol_port: u16,
    pub check_port: u16,
}

impl ServerInput {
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
        for (label, port) in [
            ("Wake-on-LAN port", self.wol_port),
            ("Check port", self.check_port),
        ] {
            if port == 0 {
                return invalid(format!("The {label} must be between 1 and 65535."));
            }
        }
        Ok(Server {
            id,
            name: name.to_owned(),
            address: address.to_owned(),
            mac,
            broadcast: broadcast.to_owned(),
            wol_port: self.wol_port,
            check_port: self.check_port,
        })
    }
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

impl Servers {
    /// Servers that are not saved (no database).
    pub fn in_memory() -> Servers {
        Servers::default()
    }

    /// Reads the table. A row that does not pass the checks of [`ServerInput::check`] is left
    /// out with a log line rather than shown with values that cannot work.
    pub fn load(db: Arc<Db>) -> Result<Servers, AppError> {
        let rows = db.read(|c| {
            let mut statement = c.prepare(
                "SELECT id, name, address, mac, broadcast, wol_port, check_port FROM servers
                 ORDER BY position, id",
            )?;
            statement
                .query_map([], |r| {
                    let port = |i: usize| -> rusqlite::Result<u16> {
                        Ok(u16::try_from(r.get::<_, i64>(i)?).unwrap_or(0))
                    };
                    Ok((
                        r.get::<_, u32>(0)?,
                        ServerInput {
                            name: r.get(1)?,
                            address: r.get(2)?,
                            mac: r.get(3)?,
                            broadcast: r.get(4)?,
                            wol_port: port(5)?,
                            check_port: port(6)?,
                        },
                    ))
                })?
                .collect::<rusqlite::Result<Vec<_>>>()
        })?;
        let list = rows
            .into_iter()
            .filter_map(|(id, input)| match input.check(id) {
                Ok(server) => Some(server),
                Err(e) => {
                    log::warn!("Server {id} in the database is left out: {e}");
                    None
                }
            })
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
                         (name, address, mac, broadcast, wol_port, check_port, position)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                        params![
                            checked.name,
                            checked.address,
                            checked.mac,
                            checked.broadcast,
                            checked.wol_port,
                            checked.check_port,
                            position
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
    pub fn update(&mut self, id: u32, input: &ServerInput) -> Result<Server, AppError> {
        let server = input.check(id)?;
        let index = self.index(id)?;
        if let Some(db) = &self.db {
            db.write(|t| {
                t.execute(
                    "UPDATE servers SET name = ?2, address = ?3, mac = ?4, broadcast = ?5,
                     wol_port = ?6, check_port = ?7 WHERE id = ?1",
                    params![
                        id,
                        server.name,
                        server.address,
                        server.mac,
                        server.broadcast,
                        server.wol_port,
                        server.check_port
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
}
