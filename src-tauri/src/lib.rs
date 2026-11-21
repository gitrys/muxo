//! Tauri layer of Muxo: takes commands from the frontend, calls `muxo_core`, sends events back.
//! No application logic lives here (see AGENTS.md).

use muxo_core::{AppError, AppInfo};
use tauri_specta::{Builder, ErrorHandlingMode, collect_commands};

#[tauri::command]
#[specta::specta]
fn app_info() -> Result<AppInfo, AppError> {
    Ok(muxo_core::app_info())
}

/// All commands and events known to the frontend. The same builder serves Tauri and the
/// TypeScript export, so `src/bindings.ts` always matches what is registered.
fn specta_builder() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new()
        // Commands resolve to { status: "ok", data } or { status: "error", error: AppError }.
        .error_handling(ErrorHandlingMode::Result)
        .commands(collect_commands![app_info])
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = specta_builder();

    tauri::Builder::default()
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
