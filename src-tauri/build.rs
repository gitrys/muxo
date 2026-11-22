fn main() -> Result<(), Box<dyn std::error::Error>> {
    // tauri-build embeds its Windows app manifest (Common Controls v6) into binaries only. Test
    // binaries that link Tauri then fail to start with STATUS_ENTRYPOINT_NOT_FOUND. So the same
    // manifest (Tauri's default, see windows-app-manifest.xml) is linked into every target instead.
    let windows_msvc = std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");

    let mut windows = tauri_build::WindowsAttributes::new();
    if windows_msvc {
        let manifest =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("windows-app-manifest.xml");
        println!("cargo:rerun-if-changed={}", manifest.display());
        println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg=/MANIFESTINPUT:{}", manifest.display());
        windows = tauri_build::WindowsAttributes::new_without_app_manifest();
    }

    tauri_build::try_build(tauri_build::Attributes::new().windows_attributes(windows))?;
    Ok(())
}
