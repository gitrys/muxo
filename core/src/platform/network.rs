//! Network drives (D58, D113): whether a path lies on another computer, and which.

use super::*;

// --- Network drives (D58) --------------------------------------------------------------------

/// Win32_LogicalDisk.DriveType of a network drive.
#[cfg(windows)]
const NETWORK_DRIVE_TYPE: u32 = 4;

/// File system types of network mounts on Linux; WSL's Windows drives (9p, drvfs) count too, as
/// they have no Recycle Bin of their own.
const NETWORK_FILE_SYSTEMS: &[&str] = &[
    "nfs",
    "nfs4",
    "cifs",
    "smb3",
    "smbfs",
    "fuse.sshfs",
    "9p",
    "drvfs",
    "afs",
    "ncpfs",
];

/// Whether `path` lies on a network drive, where deleting is final: no Recycle Bin (D58). In
/// doubt (the question failed) it counts as one, so the Recycle Bin is refused there, never risked.
pub fn is_network_path(path: &Path) -> bool {
    network_path(path)
}

#[cfg(windows)]
fn network_path(path: &Path) -> bool {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock, PoisonError};

    static DRIVES: OnceLock<Mutex<HashMap<char, bool>>> = OnceLock::new();
    let Some(letter) = drive_letter(path) else {
        // A UNC path (\\server\share) or something else that is no local drive.
        return true;
    };
    let drives = DRIVES.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(known) = drives
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&letter)
    {
        return *known;
    }
    // As the old app did (drive-type.ts): PowerShell knows the drive type without unsafe code.
    // `letter` is a single A–Z, so it cannot inject anything into the command.
    let command =
        format!("(Get-CimInstance Win32_LogicalDisk -Filter \"DeviceID='{letter}:'\").DriveType");
    let answer = run(
        Path::new("powershell.exe"),
        ["-NoProfile", "-NonInteractive", "-Command", &command],
        Duration::from_secs(10),
    );
    let Some(drive_type) = answer.ok().and_then(|out| drive_type_of(&out.stdout)) else {
        // Not remembered: the next question may get an answer.
        return true;
    };
    let network = drive_type == NETWORK_DRIVE_TYPE;
    drives
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(letter, network);
    network
}

#[cfg(not(windows))]
fn network_path(path: &Path) -> bool {
    std::fs::read_to_string("/proc/mounts").map_or(true, |mounts| mount_is_network(&mounts, path))
}

/// The drive letter of a local Windows path ("D:\\films" → 'D'), also behind `\\?\`;
/// `None` for a UNC path and anything else.
pub fn drive_letter(path: &Path) -> Option<char> {
    let text = path.to_string_lossy();
    let text = text.strip_prefix(r"\\?\").unwrap_or(&text);
    let mut chars = text.chars();
    match (chars.next(), chars.next()) {
        (Some(letter), Some(':')) if letter.is_ascii_alphabetic() => {
            Some(letter.to_ascii_uppercase())
        }
        _ => None,
    }
}

/// The computer that holds `path`, without asking it (D112): on Windows "server" for
/// `\\server\share\…`, also behind `\\?\UNC\`, and for a mapped drive letter (`Z:\…`) the server
/// of its share (D113). `None` for a local drive, on Linux (a network share there is a mount
/// point, its server is not in the path) and for anything else.
pub fn network_host(path: &Path) -> Option<String> {
    if !cfg!(windows) {
        return None;
    }
    if let Some(host) = unc_host(&path.to_string_lossy()) {
        return Some(host);
    }
    unc_host(&mapped_share(drive_letter(path)?)?)
}

/// The share a mapped drive letter stands for (D113), e.g. 'Z' → `\\server\share`, also while it
/// is not connected (a remembered mapping whose server is off). `None` for a local drive and for
/// anything Windows does not list as a network connection. Asks only Windows' own list of
/// connections, never the server, so it answers at once.
#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "Win32 has no safe way to read the share of a mapped drive, and PowerShell may hang on \
              a drive whose server is off; the call gets a static-length string and a buffer \
              with its length (D113)"
)]
pub fn mapped_share(letter: char) -> Option<String> {
    use windows_sys::Win32::Foundation::{ERROR_CONNECTION_UNAVAIL, NO_ERROR};
    use windows_sys::Win32::NetworkManagement::WNet::WNetGetConnectionW;
    if !letter.is_ascii_alphabetic() {
        return None;
    }
    let local: Vec<u16> = format!("{letter}:\0").encode_utf16().collect();
    // Far more than a share name needs; a longer one fails with ERROR_MORE_DATA and counts as
    // unknown.
    let mut remote = vec![0u16; 1024];
    let mut length = u32::try_from(remote.len()).ok()?;
    // SAFETY: `local` is a NUL-terminated UTF-16 string that lives through the call. `remote` is a
    // buffer of `length` UTF-16 units that lives through the call; Windows writes at most
    // `length` units into it and says ERROR_MORE_DATA otherwise. `length` is a valid u32 that
    // Windows may overwrite.
    let result = unsafe { WNetGetConnectionW(local.as_ptr(), remote.as_mut_ptr(), &mut length) };
    // ERROR_CONNECTION_UNAVAIL: a remembered mapping that is not connected now, with its share.
    if result != NO_ERROR && result != ERROR_CONNECTION_UNAVAIL {
        return None;
    }
    let end = remote.iter().position(|c| *c == 0).unwrap_or(remote.len());
    let share = String::from_utf16(remote.get(..end)?).ok()?;
    (!share.is_empty()).then_some(share)
}

/// Not under Linux: no drive letters there.
#[cfg(not(windows))]
pub fn mapped_share(_letter: char) -> Option<String> {
    None
}

/// The server of a UNC path in `text` (see [`network_host`]), on any system for the tests.
/// `\\?\C:\…` and devices like `\\.\pipe\…` have none.
pub fn unc_host(text: &str) -> Option<String> {
    let text = text.replace('/', "\\");
    let rest = match text.strip_prefix(r"\\?\") {
        Some(verbatim) => verbatim.strip_prefix(r"UNC\")?,
        None => text.strip_prefix(r"\\").filter(|r| !r.starts_with('.'))?,
    };
    let host = rest.split('\\').next().unwrap_or_default();
    (!host.is_empty()).then(|| host.to_owned())
}

/// The drive type PowerShell printed, e.g. "3" (local disk) or "4" (network).
pub fn drive_type_of(stdout: &[u8]) -> Option<u32> {
    String::from_utf8_lossy(stdout).trim().parse().ok()
}

/// Whether `path` lies on a network mount, by `/proc/mounts` (`mounts`): the mount with the
/// longest matching mount point decides.
pub fn mount_is_network(mounts: &str, path: &Path) -> bool {
    mounts
        .lines()
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            let (_, point, fs_type) = (fields.next()?, fields.next()?, fields.next()?);
            Some((unescape_mount(point), fs_type))
        })
        .filter(|(point, _)| path.starts_with(point))
        .max_by_key(|(point, _)| point.len())
        .is_some_and(|(_, fs_type)| NETWORK_FILE_SYSTEMS.contains(&fs_type))
}

/// `/proc/mounts` writes a space in a mount point as `\040` (octal), a tab as `\011`.
fn unescape_mount(point: &str) -> String {
    let mut out = String::new();
    let mut rest = point;
    while let Some(at) = rest.find('\\') {
        out.push_str(&rest[..at]);
        let code = rest
            .get(at + 1..at + 4)
            .and_then(|o| u8::from_str_radix(o, 8).ok());
        match code {
            Some(byte) => {
                out.push(char::from(byte));
                rest = &rest[at + 4..];
            }
            None => {
                out.push('\\');
                rest = &rest[at + 1..];
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drive_letters_and_types_are_read() {
        assert_eq!(drive_letter(Path::new(r"d:\films")), Some('D'));
        assert_eq!(drive_letter(Path::new(r"\\?\E:\films")), Some('E'));
        assert_eq!(drive_letter(Path::new(r"\\server\share")), None);
        assert_eq!(drive_letter(Path::new("/home/films")), None);
        assert_eq!(drive_type_of(b"4\r\n"), Some(4));
        assert_eq!(drive_type_of(b""), None);
    }

    #[test]
    fn the_server_of_a_unc_path_is_read_from_the_path() {
        let host = |text: &str| unc_host(text);
        assert_eq!(host(r"\\192.168.178.3\20tb1"), Some("192.168.178.3".into()));
        assert_eq!(host(r"\\NAS\films\a.mkv"), Some("NAS".into()));
        assert_eq!(host("//nas/films"), Some("nas".into()));
        assert_eq!(host(r"\\?\UNC\nas\films"), Some("nas".into()));
        assert_eq!(host(r"\\nas@SSL\DavWWWRoot"), Some("nas@SSL".into()));
        for none in [
            r"\\?\C:\films",
            r"\\.\pipe\muxo",
            r"\\",
            r"C:\films",
            "/home/films",
            "",
        ] {
            assert_eq!(host(none), None, "{none:?}");
        }
        // Only Windows reads the server from the path.
        let expected = cfg!(windows).then(|| "nas".to_owned());
        assert_eq!(network_host(Path::new(r"\\nas\films")), expected);
        assert_eq!(network_host(&std::env::temp_dir()), None);
    }

    #[cfg(windows)]
    #[test]
    fn a_mapped_drive_names_its_share_as_windows_lists_it() {
        // Asks the system for real (D113): each drive PowerShell lists with a network root must
        // give that share. Without mapped drives only the local cases are checked.
        let listed = run(
            Path::new("powershell.exe"),
            [
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                r"Get-PSDrive -PSProvider FileSystem | Where-Object { $_.DisplayRoot -like '\\*' } | ForEach-Object { $_.Name + '=' + $_.DisplayRoot }",
            ],
            Duration::from_secs(30),
        )
        .unwrap();
        for line in String::from_utf8_lossy(&listed.stdout).lines() {
            let Some((name, root)) = line.trim().split_once('=') else {
                continue;
            };
            let letter = name.chars().next().unwrap();
            assert_eq!(
                mapped_share(letter).map(|s| s.to_lowercase()),
                Some(root.to_lowercase()),
                "{letter}:"
            );
            assert_eq!(
                network_host(Path::new(&format!(r"{letter}:\films"))),
                unc_host(root),
                "{letter}:"
            );
        }
        let local = drive_letter(&std::env::temp_dir()).unwrap();
        assert_eq!(mapped_share(local), None);
        assert_eq!(network_host(&std::env::temp_dir()), None);
        assert_eq!(mapped_share('1'), None);
    }

    #[test]
    fn the_local_temp_folder_is_no_network_drive() {
        // Asks the system for real: PowerShell on Windows, /proc/mounts on Linux.
        assert!(!is_network_path(&std::env::temp_dir()));
    }

    #[test]
    fn the_longest_mount_point_decides_whether_a_path_is_on_the_network() {
        let mounts = "/dev/sda1 / ext4 rw 0 0\n\
                      server:/films /mnt/films nfs4 rw 0 0\n\
                      /dev/sdb1 /mnt/films/local ext4 rw 0 0\n\
                      //nas/my\\040share /mnt/my\\040share cifs rw 0 0\n\
                      C:\\134 /mnt/c 9p rw 0 0\n";
        assert!(!mount_is_network(mounts, Path::new("/home/me/films")));
        assert!(mount_is_network(mounts, Path::new("/mnt/films/Season 1")));
        assert!(!mount_is_network(
            mounts,
            Path::new("/mnt/films/local/a.mkv")
        ));
        assert!(mount_is_network(mounts, Path::new("/mnt/my share/a.mkv")));
        assert!(mount_is_network(mounts, Path::new("/mnt/c/Users")));
        // Only whole path parts: "/mnt/films2" is not inside "/mnt/films".
        assert!(!mount_is_network(mounts, Path::new("/mnt/films2")));
    }
}
