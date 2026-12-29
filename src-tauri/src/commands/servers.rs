//! Servers: the list, SSH setup and keys, suspend and wake, their status and the guide (moved from
//! `lib.rs`, ta06 B3).

use crate::*;

/// Whether the SSH setup guide in Settings › Servers is open.
#[tauri::command]
#[specta::specta]
pub(crate) fn server_guide_open(settings: State<'_, SharedSettings>) -> Result<bool, AppError> {
    Ok(lock_settings(&settings).server_guide_open())
}

/// Opens or folds in the SSH setup guide; kept for the next start.
#[tauri::command]
#[specta::specta]
pub(crate) fn set_server_guide_open(
    settings: State<'_, SharedSettings>,
    open: bool,
) -> Result<bool, AppError> {
    lock_settings(&settings).set_server_guide_open(open)
}

/// The servers in the order they were added (D50).
#[tauri::command]
#[specta::specta]
pub(crate) fn servers(servers: State<'_, SharedServers>) -> Result<Vec<Server>, AppError> {
    Ok(servers::lock(&servers).list().to_vec())
}

/// Adds a server from the settings; returns all servers. It is checked at once.
#[tauri::command]
#[specta::specta]
pub(crate) fn add_server(
    servers: State<'_, SharedServers>,
    monitor: State<'_, Monitor>,
    server: ServerInput,
) -> Result<Vec<Server>, AppError> {
    let list = {
        let mut servers = servers::lock(&servers);
        servers.add(&server)?;
        servers.list().to_vec()
    };
    check_servers_now(&monitor);
    Ok(list)
}

/// Replaces the fields of server `id`; returns all servers. It is checked again at once.
#[tauri::command]
#[specta::specta]
pub(crate) fn update_server(
    servers: State<'_, SharedServers>,
    monitor: State<'_, Monitor>,
    keys: State<'_, SharedSshKeys>,
    id: u32,
    server: ServerInput,
) -> Result<Vec<Server>, AppError> {
    let (list, voided) = {
        let mut servers = servers::lock(&servers);
        let was_ready = servers.get(id)?.ssh_ready;
        let updated = servers.update(id, &server)?;
        (servers.list().to_vec(), was_ready && !updated.ssh_ready)
    };
    // Another host, user or command: the old key no longer fits (D51).
    if voided && let Err(e) = keys.forget(id) {
        log::warn!("The SSH key of server {id} stays in the keyring: {e}");
    }
    check_servers_now(&monitor);
    Ok(list)
}

#[tauri::command]
#[specta::specta]
pub(crate) fn remove_server(
    servers: State<'_, SharedServers>,
    monitor: State<'_, Monitor>,
    keys: State<'_, SharedSshKeys>,
    settings: State<'_, SharedSettings>,
    power: State<'_, SharedPower>,
    id: u32,
) -> Result<Vec<Server>, AppError> {
    let list = {
        let mut servers = servers::lock(&servers);
        servers.remove(id)?;
        servers.list().to_vec()
    };
    if let Err(e) = keys.forget(id) {
        log::warn!("The SSH key of removed server {id} stays in the keyring: {e}");
    }
    // A removed server is not put to sleep after the jobs any more (D162).
    let chosen = lock_settings(&settings).after_jobs_server() == Some(id);
    if chosen {
        lock_settings(&settings).set_after_jobs_server(None)?;
        power.set_after_jobs_server(None);
    }
    check_servers_now(&monitor);
    Ok(list)
}

/// The host key of server `id` when Muxo meets it for the first time, for the user to compare
/// before anything is sent (D250); `None` once it is remembered.
#[tauri::command]
#[specta::specta]
pub(crate) async fn server_ssh_host_key(
    servers: State<'_, SharedServers>,
    id: u32,
) -> Result<Option<HostKey>, AppError> {
    let servers = Arc::clone(&servers);
    run_blocking("Reading the host key", move || {
        ssh::unknown_host_key(&servers, id)
    })
    .await
}

/// Sets up suspend by SSH with the user's password, used once and never kept (D51). `confirmed` is
/// the fingerprint the user confirmed (D250).
#[tauri::command]
#[specta::specta]
pub(crate) async fn set_up_server_ssh(
    servers: State<'_, SharedServers>,
    keys: State<'_, SharedSshKeys>,
    id: u32,
    password: String,
    confirmed: Option<String>,
) -> Result<SshSetUp, AppError> {
    let (servers, keys) = (Arc::clone(&servers), Arc::clone(&keys));
    run_blocking("Setting up SSH", move || {
        let fingerprint = ssh::set_up(&servers, &keys, id, &password, confirmed.as_deref())?;
        drop(password);
        Ok(SshSetUp {
            servers: servers::lock(&servers).list().to_vec(),
            fingerprint,
        })
    })
    .await
}

/// The authorized_keys line of server `id`, for a server that takes no passwords; makes the key
/// in the keyring when there is none yet (D51).
#[tauri::command]
#[specta::specta]
pub(crate) fn server_ssh_key_line(
    servers: State<'_, SharedServers>,
    keys: State<'_, SharedSshKeys>,
    id: u32,
) -> Result<String, AppError> {
    ssh::key_line(&servers, &keys, id)
}

/// Finishes a setup by hand once the line is on the server: logs in with the key. `confirmed` as
/// in [`set_up_server_ssh`].
#[tauri::command]
#[specta::specta]
pub(crate) async fn confirm_server_ssh(
    servers: State<'_, SharedServers>,
    keys: State<'_, SharedSshKeys>,
    id: u32,
    confirmed: Option<String>,
) -> Result<SshSetUp, AppError> {
    let (servers, keys) = (Arc::clone(&servers), Arc::clone(&keys));
    run_blocking("Checking the key", move || {
        let fingerprint = ssh::confirm(&servers, &keys, id, confirmed.as_deref())?;
        Ok(SshSetUp {
            servers: servers::lock(&servers).list().to_vec(),
            fingerprint,
        })
    })
    .await
}

/// Logs in with Muxo's key without running anything; returns the host key fingerprint.
#[tauri::command]
#[specta::specta]
pub(crate) async fn test_server_ssh(
    servers: State<'_, SharedServers>,
    keys: State<'_, SharedSshKeys>,
    id: u32,
) -> Result<String, AppError> {
    let (servers, keys) = (Arc::clone(&servers), Arc::clone(&keys));
    run_blocking("Testing SSH", move || ssh::test(&servers, &keys, id)).await
}

/// Suspends server `id` by SSH, then checks it often so "offline" shows soon.
#[tauri::command]
#[specta::specta]
pub(crate) async fn suspend_server(
    servers: State<'_, SharedServers>,
    keys: State<'_, SharedSshKeys>,
    monitor: State<'_, Monitor>,
    id: u32,
) -> Result<SuspendOutcome, AppError> {
    let (servers, keys) = (Arc::clone(&servers), Arc::clone(&keys));
    let outcome = run_blocking("Suspending", move || ssh::suspend(&servers, &keys, id)).await?;
    if let Some(monitor) = &monitor.0 {
        monitor.check_often();
    }
    Ok(outcome)
}

/// Forgets the SSH setup of server `id` (key and host key); returns all servers.
#[tauri::command]
#[specta::specta]
pub(crate) fn reset_server_ssh(
    servers: State<'_, SharedServers>,
    keys: State<'_, SharedSshKeys>,
    id: u32,
) -> Result<Vec<Server>, AppError> {
    ssh::reset(&servers, &keys, id)?;
    Ok(servers::lock(&servers).list().to_vec())
}

/// Whether each server is online now; later changes come as `ServerStatusChanged`.
#[tauri::command]
#[specta::specta]
pub(crate) fn server_statuses(monitor: State<'_, Monitor>) -> Result<Vec<ServerStatus>, AppError> {
    monitor
        .0
        .as_ref()
        .map(ServerMonitor::statuses)
        .ok_or_else(|| {
            AppError::Internal(
                "The online check of the servers is not running; see the log.".to_owned(),
            )
        })
}

/// Sends Wake on LAN to server `id` and then checks it often, so "online" shows soon. In the
/// background: finding the adapter toward the server resolves its name (D50 addendum).
#[tauri::command]
#[specta::specta]
pub(crate) async fn wake_server(
    servers: State<'_, SharedServers>,
    monitor: State<'_, Monitor>,
    id: u32,
) -> Result<(), AppError> {
    let server = servers::lock(&servers).get(id)?.clone();
    run_blocking("Wake on LAN", move || wol::wake(&server)).await?;
    if let Some(monitor) = &monitor.0 {
        monitor.check_often();
    }
    Ok(())
}

pub(crate) fn check_servers_now(monitor: &Monitor) {
    if let Some(monitor) = &monitor.0 {
        monitor.check_now();
    }
}
