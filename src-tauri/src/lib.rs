//! Tauri layer of Muxo: takes commands from the frontend, calls `muxo_core`, sends events back.
//! No application logic lives here (see AGENTS.md).

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use muxo_core::library::{self, Library, LibrarySnapshot};
use muxo_core::tools::{self, ToolsStatus};
use muxo_core::{AppError, AppInfo, mkvmerge, platform, scan};
use serde::Serialize;
use specta::Type;
use tauri::{AppHandle, State};
use tauri_specta::{Builder, ErrorHandlingMode, Event, collect_commands, collect_events};

/// The file list, shared between commands and the analysis thread.
type SharedLibrary = Arc<Mutex<Library>>;

/// Sent after every change of the file list, with the complete list.
#[derive(Debug, Clone, Serialize, Type, Event)]
pub struct LibraryChanged(LibrarySnapshot);

#[tauri::command]
#[specta::specta]
fn app_info() -> Result<AppInfo, AppError> {
    Ok(muxo_core::app_info())
}

/// The current file list, for the first render; later changes arrive as `LibraryChanged`.
#[tauri::command]
#[specta::specta]
fn library_snapshot(library: State<'_, SharedLibrary>) -> Result<LibrarySnapshot, AppError> {
    Ok(library::lock(&library).snapshot())
}

/// Adds files and folders (searched recursively for `.mkv`). Returns once the files are listed;
/// the analysis continues in the background and reports each file with `LibraryChanged`.
#[tauri::command]
#[specta::specta]
async fn add_paths(
    app: AppHandle,
    library: State<'_, SharedLibrary>,
    paths: Vec<String>,
) -> Result<(), AppError> {
    let library = Arc::clone(&library);
    let paths: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();

    let files = tauri::async_runtime::spawn_blocking(move || scan::collect_mkv_files(&paths))
        .await
        .map_err(|e| AppError::Internal(format!("Searching the folders failed: {e}.")))??;

    let (added, snapshot) = {
        let mut guard = library::lock(&library);
        let added = guard.add_pending(files);
        (added, guard.snapshot())
    };
    emit_library(&app, snapshot);

    let mkvmerge_path = platform::find_tool(&mkvmerge::TOOL, &platform::default_tool_roots());
    std::thread::spawn(move || {
        library::analyze_files(&library, &added, &mkvmerge_path, |snapshot| {
            emit_library(&app, snapshot);
        });
    });
    Ok(())
}

/// Checks MKVToolNix and ffmpeg anew on every call: where each program is and which version it
/// reports, with a hint for what is missing.
#[tauri::command]
#[specta::specta]
async fn tool_status() -> Result<ToolsStatus, AppError> {
    tauri::async_runtime::spawn_blocking(|| tools::check_tools(&platform::default_tool_roots()))
        .await
        .map_err(|e| AppError::Internal(format!("Checking the tools failed: {e}.")))
}

fn emit_library(app: &AppHandle, snapshot: LibrarySnapshot) {
    if let Err(e) = LibraryChanged(snapshot).emit(app) {
        // No log file yet (comes with the logging setting); stderr shows it during development.
        eprintln!("Sending LibraryChanged failed: {e}");
    }
}

/// All commands and events known to the frontend. The same builder serves Tauri and the
/// TypeScript export, so `src/bindings.ts` always matches what is registered.
fn specta_builder() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new()
        // Commands resolve to { status: "ok", data } or { status: "error", error: AppError }.
        .error_handling(ErrorHandlingMode::Result)
        .commands(collect_commands![
            app_info,
            library_snapshot,
            add_paths,
            tool_status
        ])
        .events(collect_events![LibraryChanged])
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = specta_builder();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(SharedLibrary::default())
        .invoke_handler(builder.invoke_handler())
        .setup(move |app| {
            builder.mount_events(app);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    /// Writes `src/bindings.ts`. Runs with `cargo test`, so the bindings are regenerated without
    /// starting the app; a changed file shows up in `git status`.
    #[test]
    fn export_typescript_bindings() {
        super::specta_builder()
            .export(
                specta_typescript::Typescript::default(),
                concat!(env!("CARGO_MANIFEST_DIR"), "/../src/bindings.ts"),
            )
            .expect("failed to export TypeScript bindings");
    }
}
