//! Tool installation without network: a test transport serves a zip built here from the real
//! mkvmerge (tools/ on Windows, the PATH on Linux) and its checksum.

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use muxo_core::AppError;
use muxo_core::db::Db;
use muxo_core::jobs::{JobKind, JobManager, JobState};
use muxo_core::mkvmerge;
use muxo_core::platform;
use muxo_core::tool_install::{self, InstallEnv, JOB_KIND, Release, ToolInstallKind, Transport};
use muxo_core::tools::{self, InstallSpec, Program, ToolPackage, VersionStyle};
use serde_json::json;
use sha2::{Digest, Sha256};

struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> TempDir {
        let dir = std::env::temp_dir().join(format!("muxo-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        TempDir(dir)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Serves texts and files from memory; `gate` (if set) holds every request until it is opened.
#[derive(Default)]
struct FakeTransport {
    texts: HashMap<String, String>,
    files: HashMap<String, PathBuf>,
    gate: Option<Arc<AtomicBool>>,
}

impl FakeTransport {
    fn wait_for_gate(&self) {
        if let Some(gate) = &self.gate {
            let start = Instant::now();
            while !gate.load(Ordering::Relaxed) && start.elapsed() < Duration::from_secs(10) {
                std::thread::sleep(Duration::from_millis(10));
            }
        }
    }
}

impl Transport for FakeTransport {
    fn text(&self, url: &str) -> Result<String, AppError> {
        self.wait_for_gate();
        tool_install::check_url(url)?;
        self.texts
            .get(url)
            .cloned()
            .ok_or_else(|| AppError::ToolFailed(format!("{url} answered HTTP 404.")))
    }

    fn download(
        &self,
        url: &str,
        destination: &Path,
        cancel: &AtomicBool,
        progress: &mut dyn FnMut(u64, Option<u64>),
    ) -> Result<(), AppError> {
        self.wait_for_gate();
        tool_install::check_url(url)?;
        if cancel.load(Ordering::Relaxed) {
            return Err(AppError::Cancelled(
                "The installation was cancelled.".to_owned(),
            ));
        }
        let source = self
            .files
            .get(url)
            .ok_or_else(|| AppError::ToolFailed(format!("{url} answered HTTP 404.")))?;
        let length = fs::copy(source, destination).unwrap();
        progress(length / 2, Some(length));
        progress(length, Some(length));
        Ok(())
    }
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

const MKVMERGE: Program = Program {
    tool: mkvmerge::TOOL,
    style: VersionStyle::MkvToolNix,
};

/// The real mkvmerge and the version it reports.
fn real_mkvmerge() -> (PathBuf, String) {
    let path = platform::find_tool(&mkvmerge::TOOL, &[repo_root()])
        .unwrap_or_else(|e| panic!("{e} These tests need mkvmerge, see tests/fixtures/README.md."));
    let version = tools::read_version(&MKVMERGE, &path).unwrap().unwrap();
    (path, version)
}

/// An installation of only mkvmerge, laid out like the MKVToolNix archive.
fn spec() -> InstallSpec {
    InstallSpec {
        package: ToolPackage::MkvToolNix,
        display_name: "MKVToolNix".to_owned(),
        programs: vec![MKVMERGE],
        archive_dir: String::new(),
        extra_files: Vec::new(),
    }
}

fn exe() -> String {
    platform::executable_name("mkvmerge")
}

/// `mkvtoolnix/<mkvmerge>` plus an unrelated file, like the real archive; returns path and SHA-256.
fn build_archive(dir: &Path, program: &Path) -> (PathBuf, String) {
    let path = dir.join("mkvtoolnix-test.zip");
    let mut zip = zip::ZipWriter::new(fs::File::create(&path).unwrap());
    let options = zip::write::SimpleFileOptions::default();
    zip.start_file("mkvtoolnix/doc/README.txt", options)
        .unwrap();
    zip.write_all(b"not installed").unwrap();
    zip.start_file(format!("mkvtoolnix/{}", exe()), options)
        .unwrap();
    zip.write_all(&fs::read(program).unwrap()).unwrap();
    zip.finish().unwrap();
    let hex = sha256_hex(&path);
    (path, hex)
}

fn sha256_hex(path: &Path) -> String {
    let hash = Sha256::digest(fs::read(path).unwrap());
    hash.iter().map(|b| format!("{b:02x}")).collect()
}

/// For job kinds whose installations the test does not follow.
fn ignore_installed() -> tool_install::OnInstalled {
    Arc::new(|_| {})
}

const ARCHIVE_URL: &str = "https://mkvtoolnix.download/windows/releases/test/mkvtoolnix-test.zip";

struct Setup {
    dir: TempDir,
    transport: FakeTransport,
    release: Release,
    program: PathBuf,
}

impl Setup {
    fn new(name: &str) -> Setup {
        let dir = TempDir::new(name);
        let (program, version) = real_mkvmerge();
        let (archive, sha256) = build_archive(&dir.0, &program);
        let mut transport = FakeTransport::default();
        transport.files.insert(ARCHIVE_URL.to_owned(), archive);
        Setup {
            release: Release {
                version,
                archive_url: ARCHIVE_URL.to_owned(),
                archive_name: "mkvtoolnix-test.zip".to_owned(),
                sha256,
                binary: false,
            },
            dir,
            transport,
            program,
        }
    }

    fn tools_root(&self) -> PathBuf {
        self.dir.0.join("tools")
    }

    fn target(&self) -> PathBuf {
        self.tools_root().join("mkvtoolnix").join(exe())
    }

    fn backup(&self) -> PathBuf {
        self.tools_root().join("_backup").join("mkvtoolnix")
    }

    fn work_dir(&self) -> PathBuf {
        self.dir.0.join("work")
    }

    fn install(&self, release: &Release, cancel: bool) -> (Result<(), AppError>, Vec<String>) {
        let messages = Mutex::new(Vec::new());
        let cancel = AtomicBool::new(cancel);
        let progress = |_: Option<f64>, message: &str| {
            messages.lock().unwrap().push(message.to_owned());
        };
        let result = tool_install::install(
            &spec(),
            release,
            &InstallEnv {
                transport: &self.transport,
                tools_root: &self.tools_root(),
                work_dir: &self.work_dir(),
                cancel: &cancel,
                progress: &progress,
            },
        );
        (result, messages.into_inner().unwrap())
    }

    fn write_old_program(&self) {
        fs::create_dir_all(self.target().parent().unwrap()).unwrap();
        fs::write(self.target(), b"old program").unwrap();
    }
}

#[test]
fn installs_into_an_empty_tools_folder() {
    let setup = Setup::new("install-empty");
    let (result, messages) = setup.install(&setup.release, false);
    result.unwrap();

    assert_eq!(
        fs::read(setup.target()).unwrap(),
        fs::read(&setup.program).unwrap()
    );
    // Only the planned program is installed, nothing else from the archive.
    assert!(!setup.tools_root().join("mkvtoolnix").join("doc").exists());
    assert!(!setup.backup().exists());
    // No empty tools/_backup is left behind either.
    assert!(!setup.tools_root().join("_backup").exists());
    assert!(!setup.work_dir().exists());
    assert!(messages.iter().any(|m| m.contains("100 %")), "{messages:?}");
    assert!(
        messages.iter().any(|m| m.starts_with("Testing")),
        "{messages:?}"
    );
}

#[test]
fn replaces_an_existing_program_and_drops_the_backup() {
    let setup = Setup::new("install-replace");
    setup.write_old_program();
    setup.install(&setup.release, false).0.unwrap();

    assert_eq!(
        fs::read(setup.target()).unwrap(),
        fs::read(&setup.program).unwrap()
    );
    assert!(!setup.backup().exists());
}

#[test]
fn a_wrong_checksum_changes_nothing() {
    let setup = Setup::new("install-checksum");
    setup.write_old_program();
    let release = Release {
        sha256: "0".repeat(64),
        ..setup.release.clone()
    };
    let error = setup.install(&release, false).0.unwrap_err();

    assert!(
        matches!(&error, AppError::ToolFailed(m) if m.contains("checksum") && m.contains("Nothing was installed")),
        "{error:?}"
    );
    assert_eq!(fs::read(setup.target()).unwrap(), b"old program");
    assert!(!setup.backup().exists());
}

#[test]
fn a_failed_probe_restores_the_previous_program() {
    let setup = Setup::new("install-probe");
    setup.write_old_program();
    // The archive holds the real mkvmerge, which does not report this version.
    let release = Release {
        version: "999.0".to_owned(),
        ..setup.release.clone()
    };
    let error = setup.install(&release, false).0.unwrap_err();

    assert!(
        matches!(&error, AppError::ToolFailed(m) if m.contains("instead of 999.0") && m.contains("restored")),
        "{error:?}"
    );
    assert_eq!(fs::read(setup.target()).unwrap(), b"old program");
    assert!(!setup.backup().exists());
}

/// mpv (D115), Windows only (Muxo leaves it to the distribution on Linux): from the release list to
/// the probe, with a zip laid out like the official one around the real mpv.exe (`tools/mpv/` or
/// `MUXO_MPV`). Only mpv.exe is installed; a release mpv does not report restores the old file.
#[cfg(windows)]
#[test]
fn mpv_installs_from_its_release_list_and_only_its_program() {
    let program = platform::find_tool(&tools::MPV, &[repo_root()])
        .unwrap_or_else(|e| panic!("{e} This test needs mpv in tools/mpv/ or MUXO_MPV."));
    let mpv = Program {
        tool: tools::MPV,
        style: VersionStyle::Mpv,
    };
    let version = tools::read_version(&mpv, &program).unwrap().unwrap();

    let dir = TempDir::new("install-mpv");
    let name = format!("mpv-v{version}-x86_64-w64-mingw32-full.zip");
    let archive = dir.0.join(&name);
    let mut zip = zip::ZipWriter::new(fs::File::create(&archive).unwrap());
    // Stored: deflating 100+ MB in a debug build takes long and tests nothing here.
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (entry, content) in [
        ("LICENSE.GPL", b"licence".to_vec()),
        ("mpv.com", b"console wrapper".to_vec()),
        ("mpv.exe", fs::read(&program).unwrap()),
    ] {
        zip.start_file(entry, options).unwrap();
        zip.write_all(&content).unwrap();
    }
    zip.finish().unwrap();

    let url = format!("https://github.com/mpv-player/mpv/releases/download/v{version}/{name}");
    let mut transport = FakeTransport::default();
    transport.texts.insert(
        "https://api.github.com/repos/mpv-player/mpv/releases/latest".to_owned(),
        json!({
            "tag_name": format!("v{version}"),
            "assets": [{
                "name": name,
                "browser_download_url": url,
                "digest": format!("sha256:{}", sha256_hex(&archive)),
            }],
        })
        .to_string(),
    );
    transport.files.insert(url, archive);
    let release = tool_install::latest_release(ToolPackage::Mpv, &transport).unwrap();
    assert_eq!(release.version, version);

    let tools_root = dir.0.join("tools");
    let target = tools_root.join("mpv").join("mpv.exe");
    let install = |release: &Release| {
        tool_install::install(
            &tools::install_spec(ToolPackage::Mpv),
            release,
            &InstallEnv {
                transport: &transport,
                tools_root: &tools_root,
                work_dir: &dir.0.join("work"),
                cancel: &AtomicBool::new(false),
                progress: &|_, _| {},
            },
        )
    };
    install(&release).unwrap();
    assert_eq!(fs::read(&target).unwrap(), fs::read(&program).unwrap());
    let installed: Vec<_> = fs::read_dir(tools_root.join("mpv"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(installed, ["mpv.exe"]);
    assert!(!tools_root.join("_backup").exists());

    // A release the program does not report: the probe fails, the previous mpv.exe comes back.
    fs::write(&target, b"old mpv").unwrap();
    let wrong = Release {
        version: "999.0".to_owned(),
        ..release
    };
    let error = install(&wrong).unwrap_err();
    assert!(
        matches!(&error, AppError::ToolFailed(m) if m.contains("instead of 999.0") && m.contains("restored")),
        "{error:?}"
    );
    assert_eq!(fs::read(&target).unwrap(), b"old mpv");
}

/// LAPSE (D121), on Windows and Linux: from the release query to the probe, with an archive laid
/// out like the official one (one top folder; zip on Windows, tar.gz on Linux) around the real
/// LAPSE and the files beside it (`tools/lapse/` or `MUXO_LAPSE`). The program, onnxruntime and the
/// speech model are installed, nothing else; a release LAPSE does not report restores all three.
#[test]
fn lapse_installs_with_the_files_it_needs_and_rolls_them_back_together() {
    let program = platform::find_tool(&tools::LAPSE, &[repo_root()]).unwrap_or_else(|e| {
        panic!("{e} This test needs LAPSE with its files in tools/lapse/ or MUXO_LAPSE.")
    });
    let lapse = Program {
        tool: tools::LAPSE,
        style: VersionStyle::Lapse,
    };
    let version = tools::read_version(&lapse, &program).unwrap().unwrap();
    let source = program.parent().unwrap();
    let onnxruntime = if cfg!(windows) {
        "onnxruntime.dll"
    } else {
        "libonnxruntime.so"
    };
    let needed = [
        platform::executable_name("lapse"),
        onnxruntime.to_owned(),
        "silero_vad.onnx".to_owned(),
    ];

    let dir = TempDir::new("install-lapse");
    let (name, top) = if cfg!(windows) {
        ("lapse-windows-x64.zip", "lapse-windows-x64")
    } else {
        ("lapse-linux-amd64.tar.gz", "lapse-linux-amd64")
    };
    let mut entries: Vec<(String, Vec<u8>)> = needed
        .iter()
        .map(|file| {
            (
                format!("{top}/{file}"),
                fs::read(source.join(file)).unwrap(),
            )
        })
        .collect();
    entries.push((format!("{top}/LICENSE"), b"GPL-3.0".to_vec()));
    entries.push((format!("{top}/README.md"), b"readme".to_vec()));
    let archive = dir.0.join(name);
    if cfg!(windows) {
        let mut zip = zip::ZipWriter::new(fs::File::create(&archive).unwrap());
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        for (entry, content) in &entries {
            zip.start_file(entry, options).unwrap();
            zip.write_all(content).unwrap();
        }
        zip.finish().unwrap();
    } else {
        let gz = flate2::write::GzEncoder::new(
            fs::File::create(&archive).unwrap(),
            flate2::Compression::fast(),
        );
        let mut tar = tar::Builder::new(gz);
        for (entry, content) in &entries {
            let mut header = tar::Header::new_gnu();
            header.set_size(content.len() as u64);
            header.set_mode(0o755);
            header.set_cksum();
            tar.append_data(&mut header, entry, content.as_slice())
                .unwrap();
        }
        tar.into_inner().unwrap().finish().unwrap();
    }

    let url =
        format!("https://github.com/Schwponaco-org/lapse/releases/download/v{version}/{name}");
    let mut transport = FakeTransport::default();
    transport.texts.insert(
        "https://api.github.com/repos/Schwponaco-org/lapse/releases/latest".to_owned(),
        json!({
            "tag_name": format!("v{version}"),
            "assets": [{
                "name": name,
                "browser_download_url": url,
                "digest": format!("sha256:{}", sha256_hex(&archive)),
            }],
        })
        .to_string(),
    );
    transport.files.insert(url, archive);
    let release = tool_install::latest_release(ToolPackage::Lapse, &transport).unwrap();
    assert_eq!(release.version, version);

    let tools_root = dir.0.join("tools");
    let folder = tools_root.join("lapse");
    let install = |release: &Release| {
        tool_install::install(
            &tools::install_spec(ToolPackage::Lapse),
            release,
            &InstallEnv {
                transport: &transport,
                tools_root: &tools_root,
                work_dir: &dir.0.join("work"),
                cancel: &AtomicBool::new(false),
                progress: &|_, _| {},
            },
        )
    };
    install(&release).unwrap();
    for file in &needed {
        assert_eq!(
            fs::read(folder.join(file)).unwrap(),
            fs::read(source.join(file)).unwrap(),
            "{file}"
        );
    }
    let mut installed: Vec<_> = fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    installed.sort();
    let mut expected = needed.to_vec();
    expected.sort();
    assert_eq!(installed, expected, "no LICENSE or README.md");
    assert!(!tools_root.join("_backup").exists());

    // A release the program does not report: the probe fails, all three old files come back.
    for file in &needed {
        fs::write(folder.join(file), format!("old {file}")).unwrap();
    }
    let wrong = Release {
        version: "999.0".to_owned(),
        ..release
    };
    let error = install(&wrong).unwrap_err();
    assert!(
        matches!(&error, AppError::ToolFailed(m) if m.contains("restored")),
        "{error:?}"
    );
    for file in &needed {
        assert_eq!(
            fs::read_to_string(folder.join(file)).unwrap(),
            format!("old {file}")
        );
    }
}

#[test]
fn a_failed_probe_removes_a_program_that_was_not_there_before() {
    let setup = Setup::new("install-probe-new");
    let release = Release {
        version: "999.0".to_owned(),
        ..setup.release.clone()
    };
    assert!(setup.install(&release, false).0.is_err());
    assert!(!setup.target().exists());
}

#[test]
fn a_cancelled_installation_changes_nothing() {
    let setup = Setup::new("install-cancel");
    setup.write_old_program();
    let error = setup.install(&setup.release, true).0.unwrap_err();

    assert!(matches!(error, AppError::Cancelled(_)), "{error:?}");
    assert_eq!(fs::read(setup.target()).unwrap(), b"old program");
    assert!(!setup.work_dir().exists());
}

/// What a crash between "copy" and "drop the marker" leaves behind.
fn leave_pending_marker(setup: &Setup, marker: serde_json::Value) {
    fs::create_dir_all(setup.target().parent().unwrap()).unwrap();
    fs::write(setup.target(), b"half installed").unwrap();
    fs::write(
        setup.tools_root().join("mkvtoolnix").join("added.txt"),
        b"x",
    )
    .unwrap();
    let saved = setup.backup().join("mkvtoolnix").join(exe());
    fs::create_dir_all(saved.parent().unwrap()).unwrap();
    fs::write(&saved, b"old program").unwrap();
    fs::write(setup.backup().join("install.json"), marker.to_string()).unwrap();
}

#[test]
fn a_pending_installation_is_restored() {
    let setup = Setup::new("install-pending");
    leave_pending_marker(
        &setup,
        json!({
            "overwritten": [format!("mkvtoolnix/{}", exe())],
            "created": ["mkvtoolnix/added.txt"]
        }),
    );

    assert!(tool_install::restore_pending(&setup.tools_root(), ToolPackage::MkvToolNix).unwrap());
    assert_eq!(fs::read(setup.target()).unwrap(), b"old program");
    assert!(
        !setup
            .tools_root()
            .join("mkvtoolnix")
            .join("added.txt")
            .exists()
    );
    assert!(!setup.backup().exists());
    assert!(!setup.tools_root().join("_backup").exists());
    // Nothing pending any more.
    assert!(!tool_install::restore_pending(&setup.tools_root(), ToolPackage::MkvToolNix).unwrap());
}

#[test]
fn a_marker_with_a_path_outside_the_tools_folder_is_refused() {
    let setup = Setup::new("install-marker-path");
    leave_pending_marker(
        &setup,
        json!({ "overwritten": [], "created": ["../../outside.txt"] }),
    );
    let outside = setup.dir.0.join("outside.txt");
    fs::write(&outside, b"keep me").unwrap();

    assert!(tool_install::restore_pending(&setup.tools_root(), ToolPackage::MkvToolNix).is_err());
    assert_eq!(fs::read(&outside).unwrap(), b"keep me");
}

#[test]
fn the_job_kind_restores_an_interrupted_installation() {
    let setup = Setup::new("install-recover");
    leave_pending_marker(
        &setup,
        json!({ "overwritten": [format!("mkvtoolnix/{}", exe())], "created": [] }),
    );
    let kind = ToolInstallKind::new(
        Arc::new(FakeTransport::default()),
        setup.tools_root(),
        setup.dir.0.join("temp"),
        ignore_installed(),
    );

    kind.recover(&json!({ "package": "mkvtoolnix" })).unwrap();
    assert_eq!(fs::read(setup.target()).unwrap(), b"old program");
}

#[test]
fn installation_jobs_are_refused_on_linux_and_not_queued_twice_on_windows() {
    let dir = TempDir::new("install-enqueue");
    let gate = Arc::new(AtomicBool::new(false));
    let transport = FakeTransport {
        gate: Some(Arc::clone(&gate)),
        ..FakeTransport::default()
    };
    let kinds: Vec<Arc<dyn JobKind>> = vec![Arc::new(ToolInstallKind::new(
        Arc::new(transport),
        dir.0.join("tools"),
        dir.0.join("temp"),
        ignore_installed(),
    ))];
    let (sender, snapshots) = mpsc::channel();
    let jobs = JobManager::start(Arc::new(Db::open_in(&dir.0).unwrap()), kinds, move |s| {
        let _ = sender.send(s);
    })
    .unwrap();

    let first = tool_install::enqueue_install(&jobs, ToolPackage::MkvToolNix);
    if cfg!(windows) {
        let id = first.unwrap();
        let second = tool_install::enqueue_install(&jobs, ToolPackage::MkvToolNix);
        assert!(
            matches!(&second, Err(AppError::InvalidState(m)) if m.contains("already being installed")),
            "{second:?}"
        );
        // Another package is not blocked.
        assert!(tool_install::enqueue_install(&jobs, ToolPackage::Ffmpeg).is_ok());
        let job = jobs
            .snapshot()
            .unwrap()
            .jobs
            .into_iter()
            .find(|j| j.id == id)
            .unwrap();
        assert_eq!(job.kind, JOB_KIND);
        assert_eq!(job.subject.as_deref(), Some("mkvtoolnix"));

        // Cancel while the job waits for the network; it ends as cancelled, not failed.
        let deadline = Instant::now() + Duration::from_secs(10);
        while jobs
            .snapshot()
            .unwrap()
            .jobs
            .iter()
            .find(|j| j.id == id)
            .unwrap()
            .state
            != JobState::Running
        {
            assert!(Instant::now() < deadline, "the job never started");
            std::thread::sleep(Duration::from_millis(10));
        }
        jobs.cancel(id).unwrap();
        gate.store(true, Ordering::Relaxed);
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let snapshot = snapshots.recv_timeout(Duration::from_secs(10)).unwrap();
            if snapshot
                .jobs
                .iter()
                .any(|j| j.id == id && j.state == JobState::Cancelled)
            {
                break;
            }
            assert!(Instant::now() < deadline, "the job was not cancelled");
        }
    } else {
        assert!(
            matches!(&first, Err(AppError::InvalidState(m)) if m.contains("only on Windows")),
            "{first:?}"
        );
        assert!(jobs.snapshot().unwrap().jobs.is_empty());
    }
    gate.store(true, Ordering::Relaxed);
    jobs.shutdown();
}

#[test]
fn the_job_reports_a_successful_installation_and_only_that() {
    let dir = TempDir::new("install-callback");
    let (mkvmerge, version) = real_mkvmerge();
    let mkvpropedit = platform::find_tool(&tools::MKVPROPEDIT, &[repo_root()]).unwrap();

    // Laid out like the real MKVToolNix archive, at the addresses `latest_release` asks.
    let archive_name = format!("mkvtoolnix-64-bit-{version}.zip");
    let archive = dir.0.join(&archive_name);
    let mut zip = zip::ZipWriter::new(fs::File::create(&archive).unwrap());
    for program in [&mkvmerge, &mkvpropedit] {
        let name = program.file_name().unwrap().to_string_lossy();
        zip.start_file(
            format!("mkvtoolnix/{name}"),
            zip::write::SimpleFileOptions::default(),
        )
        .unwrap();
        zip.write_all(&fs::read(program).unwrap()).unwrap();
    }
    zip.finish().unwrap();
    let base = format!("https://mkvtoolnix.download/windows/releases/{version}");
    let mut transport = FakeTransport::default();
    transport.texts.insert(
        "https://mkvtoolnix.download/latest-release.xml".to_owned(),
        format!(
            "<mkvtoolnix-releases><latest-source><version>{version}</version></latest-source></mkvtoolnix-releases>"
        ),
    );
    transport.texts.insert(
        format!("{base}/sha256sums.txt"),
        format!("{}  {archive_name}\n", sha256_hex(&archive)),
    );
    transport
        .files
        .insert(format!("{base}/{archive_name}"), archive);
    // ffmpeg is not served, so its installation fails.

    let installed = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&installed);
    let kinds: Vec<Arc<dyn JobKind>> = vec![Arc::new(ToolInstallKind::new(
        Arc::new(transport),
        dir.0.join("tools"),
        dir.0.join("temp"),
        Arc::new(move |package| seen.lock().unwrap().push(package)),
    ))];
    let jobs = JobManager::start(Arc::new(Db::open_in(&dir.0).unwrap()), kinds, |_| {}).unwrap();
    // Queued directly: `enqueue_install` refuses on Linux, the job itself works everywhere.
    let ok = jobs
        .enqueue(
            JOB_KIND,
            "Install MKVToolNix",
            Some("mkvtoolnix"),
            &json!({ "package": "mkvtoolnix" }),
        )
        .unwrap();
    let failing = jobs
        .enqueue(
            JOB_KIND,
            "Install ffmpeg",
            Some("ffmpeg"),
            &json!({ "package": "ffmpeg" }),
        )
        .unwrap();

    let deadline = Instant::now() + Duration::from_secs(60);
    let finished = loop {
        let snapshot = jobs.snapshot().unwrap();
        if snapshot
            .jobs
            .iter()
            .all(|j| !matches!(j.state, JobState::Queued | JobState::Running))
        {
            break snapshot;
        }
        assert!(Instant::now() < deadline, "the jobs did not finish");
        std::thread::sleep(Duration::from_millis(20));
    };
    jobs.shutdown();

    let state = |id: u32| finished.jobs.iter().find(|j| j.id == id).unwrap().state;
    assert_eq!(state(ok), JobState::Succeeded, "{finished:?}");
    assert_eq!(state(failing), JobState::Failed, "{finished:?}");
    assert_eq!(*installed.lock().unwrap(), vec![ToolPackage::MkvToolNix]);
}

// --- One program file, updates (D67) ----------------------------------------------------------------

#[test]
fn a_release_that_is_the_program_itself_installs_as_it() {
    // alass comes for Linux as the program, not in an archive.
    let setup = Setup::new("install-binary");
    let url = "https://github.com/kaegi/alass/releases/download/v1/program";
    let mut transport = FakeTransport::default();
    transport
        .files
        .insert(url.to_owned(), setup.program.clone());
    let release = Release {
        archive_url: url.to_owned(),
        archive_name: "program".to_owned(),
        sha256: sha256_hex(&setup.program),
        binary: true,
        ..setup.release.clone()
    };
    let cancel = AtomicBool::new(false);
    tool_install::install(
        &spec(),
        &release,
        &InstallEnv {
            transport: &transport,
            tools_root: &setup.tools_root(),
            work_dir: &setup.work_dir(),
            cancel: &cancel,
            progress: &|_, _| {},
        },
    )
    .unwrap();
    assert_eq!(
        fs::read(setup.target()).unwrap(),
        fs::read(&setup.program).unwrap()
    );
    assert!(!setup.work_dir().exists());
}

fn found(version: &str) -> tools::ProgramStatus {
    tools::ProgramStatus {
        name: "program".to_owned(),
        state: tools::ProgramState::Found {
            path: "x".to_owned(),
            source: platform::ToolSource::ToolsFolder,
            version: Some(version.to_owned()),
        },
    }
}

fn package(
    package: ToolPackage,
    installable: bool,
    programs: Vec<tools::ProgramStatus>,
) -> tools::PackageStatus {
    tools::PackageStatus {
        package,
        display_name: package.key().to_owned(),
        ready: true,
        programs,
        hint: None,
        warning: None,
        installable,
        optional: false,
        folder: None,
        pending_update: None,
    }
}

fn optional_missing() -> tools::OptionalToolStatus {
    tools::OptionalToolStatus {
        display_name: "x".to_owned(),
        purpose: "x".to_owned(),
        state: tools::ProgramState::Missing,
        hint: None,
        too_old: false,
    }
}

#[test]
fn updates_are_offered_for_newer_releases_of_installable_packages() {
    let mut transport = FakeTransport::default();
    transport.texts.insert(
        "https://api.github.com/repos/kaegi/alass/releases/latest".to_owned(),
        r#"{"tag_name":"v2.0.0","assets":[
            {"name":"alass-linux64","browser_download_url":"https://github.com/kaegi/alass/releases/download/v2.0.0/alass-linux64","digest":null},
            {"name":"alass-windows64.zip","browser_download_url":"https://github.com/kaegi/alass/releases/download/v2.0.0/alass-windows64.zip","digest":null}]}"#
            .to_owned(),
    );
    let status = tools::ToolsStatus {
        packages: vec![
            // alass 1.0.2 found: 2.0.0 is newer.
            package(ToolPackage::Alass, true, vec![found("1.0.2")]),
            // MKVToolNix: its source does not answer here; the others go on.
            package(ToolPackage::MkvToolNix, true, vec![found("103.0")]),
            // ffmpeg in a folder the user chose: not Muxo's to update, not even looked up.
            package(ToolPackage::Ffmpeg, false, vec![found("9.0")]),
        ],
        seven_zip: optional_missing(),
    };
    let updates = tool_install::check_updates(&transport, &status);
    assert_eq!(updates.len(), 2);
    let alass = &updates[0];
    assert_eq!(alass.package, ToolPackage::Alass);
    assert_eq!(alass.latest.as_deref(), Some("2.0.0"));
    assert_eq!(alass.installed.as_deref(), Some("1.0.2"));
    assert!(alass.newer);
    let mkvtoolnix = &updates[1];
    assert!(mkvtoolnix.latest.is_none() && !mkvtoolnix.newer);
    assert!(
        mkvtoolnix
            .error
            .as_deref()
            .is_some_and(|e| e.contains("404"))
    );

    // The same version: nothing to do.
    let current = tools::ToolsStatus {
        packages: vec![package(ToolPackage::Alass, true, vec![found("2.0.0")])],
        ..status
    };
    assert!(!tool_install::check_updates(&transport, &current)[0].newer);
}

/// The cases of the window's `tool-updates.test.ts` before D84: a newer release stays pending
/// until the package has it, and only for what Muxo may update.
#[test]
fn an_update_is_pending_until_the_package_has_it() {
    let update = tool_install::ToolUpdate {
        package: ToolPackage::Alass,
        latest: Some("2.0.0".to_owned()),
        installed: Some("1.0.2".to_owned()),
        newer: true,
        error: None,
    };
    let updates = std::slice::from_ref(&update);
    let alass = |version: &str, installable: bool| {
        package(ToolPackage::Alass, installable, vec![found(version)])
    };
    assert_eq!(
        tool_install::pending_update(&alass("1.0.2", true), updates).as_deref(),
        Some("2.0.0")
    );
    // After the update the check is stale, the status is not.
    assert_eq!(
        tool_install::pending_update(&alass("2.0.0", true), updates),
        None
    );
    assert_eq!(
        tool_install::pending_update(&alass("1.0.2", true), &[]),
        None
    );
    // Not Muxo's to update (a folder is chosen).
    assert_eq!(
        tool_install::pending_update(&alass("1.0.2", false), updates),
        None
    );

    let mut status = tools::ToolsStatus {
        packages: vec![alass("1.0.2", true)],
        seven_zip: optional_missing(),
    };
    tool_install::apply_pending_updates(&mut status, updates);
    assert_eq!(status.packages[0].pending_update.as_deref(), Some("2.0.0"));
}
