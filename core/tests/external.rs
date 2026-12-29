//! Subtitle files added to a video (MVP 8, D34), against a real video and real subtitle files:
//! picked up next to the video, copied, read, kept across a restart, written by the remux.

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use muxo_core::analysis::{self, AnalysisTools};
use muxo_core::db::Db;
use muxo_core::edits::TrackChange;
use muxo_core::external::{self, SubtitleStore};
use muxo_core::library::{self, FileStatus, Library};
use muxo_core::mkvmerge::{self, Track, TrackKind};
use muxo_core::platform::{self, Tool};
use muxo_core::proposal::{Proposal, QuickEditBlocker};
use muxo_core::remux::{self, RemuxRequest};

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

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn mkvmerge_path() -> PathBuf {
    platform::find_tool(&mkvmerge::TOOL, &[repo_root()])
        .unwrap_or_else(|e| panic!("{e} These tests need mkvmerge, see tests/fixtures/README.md."))
}

const SRT_DE: &str = "1\r\n00:00:01,000 --> 00:00:02,000\r\nHallo\r\n\r\n2\r\n00:00:03,000 --> 00:00:04,000\r\nTschüss\r\n";
const ASS_EN: &str = "[Script Info]\nScriptType: v4.00+\n\n[V4+ Styles]\nFormat: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding\nStyle: Default,Arial,20,&H00FFFFFF,&H000000FF,&H00000000,&H00000000,0,0,0,0,100,100,0,0,1,2,0,2,10,10,10,1\n\n[Events]\nFormat: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\nDialogue: 0,0:00:01.00,0:00:02.00,Default,,0,0,0,,[door opens] Hi\nDialogue: 0,0:00:03.00,0:00:04.00,Default,,0,0,0,,Bye\n";
/// "Grüße aus Köln" in Windows-1252, as older subtitles often are.
const SRT_FR_1252: &[u8] = b"1\r\n00:00:01,000 --> 00:00:02,000\r\nGr\xfc\xdfe aus K\xf6ln\r\n";

struct Setup {
    _dir: TempDir,
    data: PathBuf,
    film: PathBuf,
    key: String,
    store: SubtitleStore,
}

/// `media/Film (2020).mkv` with three subtitles that belong to it and one that does not.
fn setup(name: &str) -> Setup {
    let dir = TempDir::new(name);
    let media = dir.0.join("media");
    fs::create_dir_all(&media).unwrap();
    let film = media.join("Film (2020).mkv");
    fs::copy(
        repo_root().join("tests/fixtures/movies/test-de-movie.mkv"),
        &film,
    )
    .unwrap();
    fs::write(media.join("Film (2020).de.forced.srt"), SRT_DE).unwrap();
    fs::write(media.join("Film (2020).en.sdh.ass"), ASS_EN).unwrap();
    fs::write(media.join("Film (2020).fr.srt"), SRT_FR_1252).unwrap();
    fs::write(media.join("Other.de.srt"), SRT_DE).unwrap();
    let data = dir.0.join("data");
    let store = SubtitleStore::new(data.join("subtitles"), true);
    let key = film.to_string_lossy().into_owned();
    Setup {
        data,
        film,
        key,
        store,
        _dir: dir,
    }
}

fn open(data: &Path) -> Arc<Db> {
    Arc::new(Db::open_in(data).unwrap())
}

fn analyse(library: &Mutex<Library>, setup: &Setup, files: &[PathBuf]) {
    let tools = AnalysisTools {
        mkvmerge: Ok(mkvmerge_path()),
        ffprobe: None,
    };
    analysis::analyze_with_subtitles(
        library,
        files,
        &tools,
        Some(&setup.store),
        1,
        &AtomicBool::new(false),
        |_, _| {},
    );
}

fn ready(library: &Library, key: &str) -> (Vec<Track>, Proposal) {
    let file = library
        .snapshot()
        .files
        .into_iter()
        .find(|f| f.path == key)
        .unwrap();
    match file.status {
        FileStatus::Ready { tracks, proposal } => (tracks, *proposal),
        other => panic!("not analysed: {other:?}"),
    }
}

/// ID, language, forced, hearing impaired, cues and character set of an added subtitle.
type Summary<'a> = (
    u32,
    Option<&'a str>,
    bool,
    bool,
    Option<u32>,
    Option<&'a str>,
);

fn external(tracks: &[Track]) -> Vec<&Track> {
    tracks.iter().filter(|t| t.external.is_some()).collect()
}

#[test]
fn subtitles_next_to_the_video_are_copied_and_join_the_tracks() {
    let setup = setup("external-sidecars");
    let (library, _) = Library::load(open(&setup.data)).unwrap();
    let library = Mutex::new(library);
    let added = library::lock(&library).add_pending(vec![setup.film.clone()]);
    analyse(&library, &setup, &added.to_analyze);

    let (tracks, _) = ready(&library::lock(&library), &setup.key);
    let added = external(&tracks);
    let summary: Vec<Summary<'_>> = added
        .iter()
        .map(|t| {
            let source = t.external.as_ref().unwrap();
            (
                t.id,
                t.language_ietf.as_deref(),
                t.flags.forced,
                t.flags.hearing_impaired,
                t.cues,
                source.charset.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        summary,
        vec![
            (1000, Some("de"), true, false, Some(2), Some("UTF-8")),
            (1001, Some("en"), false, true, Some(2), Some("UTF-8")),
            (
                1002,
                Some("fr"),
                false,
                false,
                Some(1),
                Some("windows-1252")
            ),
        ],
        "Other.de.srt does not belong to the film"
    );
    for track in &added {
        assert_eq!(track.kind, TrackKind::Subtitles);
        let source = track.external.as_ref().unwrap();
        let copy = Path::new(&source.path);
        assert!(copy.starts_with(setup.store.root()), "{}", copy.display());
        assert!(copy.is_file());
        assert!(!source.missing);
    }
    assert!(
        setup.film.with_file_name("Film (2020).fr.srt").is_file(),
        "the user's file stays"
    );

    // Analysed again: nothing is added twice, and a file put next to the video since (an export,
    // say) does not join either: only a new video takes the files next to it (D96).
    fs::write(setup.film.with_file_name("Film (2020).it.srt"), SRT_DE).unwrap();
    let again = library::lock(&library).reanalyze(std::slice::from_ref(&setup.key));
    analyse(&library, &setup, &again);
    assert_eq!(
        external(&ready(&library::lock(&library), &setup.key).0).len(),
        3
    );
    drop(library);

    // After a restart the added subtitles are there, read from the database.
    let (library, to_analyze) = Library::load(open(&setup.data)).unwrap();
    assert!(to_analyze.is_empty());
    assert_eq!(external(&ready(&library, &setup.key).0).len(), 3);
}

#[test]
fn a_video_added_but_not_analysed_before_a_restart_still_takes_its_subtitles() {
    let setup = setup("external-restart");
    let (mut library, _) = Library::load(open(&setup.data)).unwrap();
    library.add_pending(vec![setup.film.clone()]);
    drop(library);
    // Muxo closed before the analysis: the row is stored as pending.
    let (library, to_analyze) = Library::load(open(&setup.data)).unwrap();
    assert_eq!(to_analyze, std::slice::from_ref(&setup.film));
    let library = Mutex::new(library);
    analyse(&library, &setup, &to_analyze);
    assert_eq!(
        external(&ready(&library::lock(&library), &setup.key).0).len(),
        3,
        "still new after the restart"
    );
}

#[test]
fn switched_off_nothing_next_to_the_video_is_added() {
    let setup = setup("external-off");
    setup.store.set_sidecars(false);
    let (library, _) = Library::load(open(&setup.data)).unwrap();
    let library = Mutex::new(library);
    let added = library::lock(&library).add_pending(vec![setup.film.clone()]);
    analyse(&library, &setup, &added.to_analyze);
    assert!(external(&ready(&library::lock(&library), &setup.key).0).is_empty());
}

/// mkvextract, where there is one (the Linux test machine), to read back a subtitle's text.
fn mkvextract() -> Option<PathBuf> {
    let tool = Tool {
        name: "mkvextract",
        folder: "mkvtoolnix",
        env_var: "MUXO_MKVEXTRACT",
    };
    platform::find_tool(&tool, &[repo_root()]).ok()
}

#[test]
fn the_remux_writes_the_added_subtitles_with_their_language_flags_and_text() {
    let setup = setup("external-remux");
    let (library, _) = Library::load(open(&setup.data)).unwrap();
    let library = Mutex::new(library);
    let added = library::lock(&library).add_pending(vec![setup.film.clone()]);
    analyse(&library, &setup, &added.to_analyze);
    {
        let mut library = library::lock(&library);
        for id in [1000, 1001, 1002] {
            library
                .edit_track(&setup.key, id, TrackChange::Keep(Some(true)))
                .unwrap();
        }
    }
    let (tracks, proposal) = ready(&library::lock(&library), &setup.key);
    assert_eq!(
        proposal.quick_edit.blocker,
        Some(QuickEditBlocker::External),
        "Quick-Edit cannot put a file in"
    );
    assert_eq!(remux::missing_external(&tracks, &proposal), None);

    let out = setup.data.join("out");
    fs::create_dir_all(&out).unwrap();
    let outcome = remux::remux_file(
        &RemuxRequest {
            mkvmerge: &mkvmerge_path(),
            source: &setup.film,
            tracks: &tracks,
            proposal: &proposal,
            output_dir: &out,
            name: "Film",
            partial: &out.join("Film.partial.mkv"),
        },
        None,
        |_| {},
    )
    .unwrap();
    // The added subtitles count in the check after the remux (D131) like the file's own.
    assert_eq!(outcome.differences, Vec::<String>::new());
    let written = mkvmerge::identify(&mkvmerge_path(), Path::new(&outcome.output)).unwrap();
    let subtitles: Vec<&Track> = written
        .iter()
        .filter(|t| t.kind == TrackKind::Subtitles)
        .collect();
    // The proposed order of the kept subtitles, the added ones among them.
    let expected: Vec<(Option<String>, bool, bool)> = proposal
        .tracks
        .iter()
        .filter(|p| p.keep)
        .filter(|p| {
            tracks
                .iter()
                .any(|t| t.id == p.id && t.kind == TrackKind::Subtitles)
        })
        .map(|p| {
            (
                p.language.value.clone(),
                p.forced.value,
                p.hearing_impaired.value,
            )
        })
        .collect();
    let got: Vec<(Option<String>, bool, bool)> = subtitles
        .iter()
        .map(|t| {
            (
                t.language_ietf.clone(),
                t.flags.forced,
                t.flags.hearing_impaired,
            )
        })
        .collect();
    assert_eq!(got, expected);
    for language in ["de", "en", "fr"] {
        assert!(
            got.iter().any(|(l, _, _)| l.as_deref() == Some(language)),
            "{language} is in the new file: {got:?}"
        );
    }

    // The Windows-1252 text arrives as "Grüße aus Köln" (read back where mkvextract is).
    if let Some(mkvextract) = mkvextract() {
        let position = subtitles
            .iter()
            .position(|t| t.language_ietf.as_deref() == Some("fr"))
            .unwrap();
        let id = subtitles[position].id;
        let extracted = out.join("fr.srt");
        let output = platform::run(
            &mkvextract,
            [
                std::ffi::OsString::from(&outcome.output),
                "tracks".into(),
                format!("{id}:{}", extracted.display()).into(),
            ],
            std::time::Duration::from_secs(30),
        )
        .unwrap();
        assert_eq!(output.exit_code, Some(0), "{}", output.messages());
        let text = fs::read_to_string(&extracted).unwrap();
        assert!(text.contains("Grüße aus Köln"), "{text}");
    } else {
        eprintln!("No mkvextract here: the text of the Windows-1252 subtitle is not read back.");
    }
}

#[test]
fn a_missing_copy_stops_the_remux_and_removing_deletes_only_the_copy() {
    let setup = setup("external-missing");
    let (library, _) = Library::load(open(&setup.data)).unwrap();
    let library = Mutex::new(library);
    let added = library::lock(&library).add_pending(vec![setup.film.clone()]);
    analyse(&library, &setup, &added.to_analyze);
    library::lock(&library)
        .edit_track(&setup.key, 1000, TrackChange::Keep(Some(true)))
        .unwrap();

    let (tracks, _) = ready(&library::lock(&library), &setup.key);
    let copy = PathBuf::from(
        &tracks
            .iter()
            .find(|t| t.id == 1000)
            .unwrap()
            .external
            .as_ref()
            .unwrap()
            .path,
    );
    fs::remove_file(&copy).unwrap();
    drop(library);
    // Read again (a restart), the copy is marked missing and the remux names it.
    let (library, _) = Library::load(open(&setup.data)).unwrap();
    let (tracks, proposal) = ready(&library, &setup.key);
    let gone = tracks.iter().find(|t| t.id == 1000).unwrap();
    assert!(gone.external.as_ref().unwrap().missing);
    assert_eq!(
        remux::missing_external(&tracks, &proposal).as_deref(),
        Some("Film (2020).de.forced.srt")
    );

    // Removing a subtitle deletes Muxo's copy, never the user's file.
    let mut library = library;
    let removed = library.remove_external(&setup.key, 1001).unwrap();
    let removed_copy = PathBuf::from(&removed.track.external.as_ref().unwrap().path);
    external::remove_copy(&removed);
    assert!(!removed_copy.exists());
    assert!(
        setup
            .film
            .with_file_name("Film (2020).en.sdh.ass")
            .is_file()
    );
    assert!(ready(&library, &setup.key).0.iter().all(|t| t.id != 1001));

    // A file that leaves the list takes its copies with it.
    let folder = external::folder_for(setup.store.root(), &setup.film);
    assert!(folder.is_dir());
    library.remove(std::slice::from_ref(&setup.key));
    external::remove_folder(setup.store.root(), &setup.film);
    assert!(!folder.exists());
}

#[test]
fn import_all_takes_each_file_once_counts_ids_on_and_names_failures() {
    let setup = setup("external-import-all");
    let media = setup.film.parent().unwrap().to_path_buf();
    let notes = media.join("notes.txt");
    fs::write(&notes, b"not a subtitle").unwrap();
    let de = media.join("Film (2020).de.forced.srt");
    let en = media.join("Film (2020).en.sdh.ass");
    let originals = vec![de.clone(), de.clone(), notes.clone(), en.clone()];

    let imported = external::import_all(
        &mkvmerge_path(),
        setup.store.root(),
        &setup.film,
        &originals,
        &[],
        1000,
        None,
    );
    let ids: Vec<u32> = imported.added.iter().map(|e| e.id).collect();
    assert_eq!(ids, vec![1000, 1001]);
    assert_eq!(
        imported.known,
        vec![de.clone()],
        "the second de is the same file"
    );
    assert_eq!(imported.failed.len(), 1);
    assert_eq!(imported.failed[0].0, notes);

    // With those added, the same list adds nothing.
    let again = external::import_all(
        &mkvmerge_path(),
        setup.store.root(),
        &setup.film,
        &[de.clone(), en.clone()],
        &imported.added,
        1002,
        None,
    );
    assert!(again.added.is_empty());
    assert_eq!(again.known, vec![de, en]);
}

#[test]
fn a_subtitle_inside_a_zip_is_added_without_unpacking_it() {
    use std::io::Write;
    let setup = setup("external-zip");
    let media = setup.film.parent().unwrap().to_path_buf();
    let zip_path = media.join("subs.zip");
    let mut zip = zip::ZipWriter::new(fs::File::create(&zip_path).unwrap());
    zip.start_file(
        "German/Film (2020).de.srt",
        zip::write::SimpleFileOptions::default(),
    )
    .unwrap();
    zip.write_all(SRT_DE.as_bytes()).unwrap();
    zip.finish().unwrap();

    let original = zip_path.join("German").join("Film (2020).de.srt");
    let imported = external::import_all(
        &mkvmerge_path(),
        setup.store.root(),
        &setup.film,
        std::slice::from_ref(&original),
        &[],
        1000,
        None,
    );
    assert!(imported.failed.is_empty(), "{:?}", imported.failed);
    let added = &imported.added[0];
    assert_eq!(added.original, original.to_string_lossy());
    assert_eq!(added.track.language_ietf.as_deref(), Some("de"));
    // Nothing was unpacked next to the archive.
    assert!(!media.join("German").exists());
}

#[test]
fn folders_of_copies_no_listed_file_uses_go_on_start() {
    let setup = setup("external-orphans");
    let root = setup.store.root().to_path_buf();
    let listed = external::folder_for(&root, &setup.film);
    let orphan = external::folder_for(&root, &setup.film.with_file_name("Gone (2001).mkv"));
    for folder in [&listed, &orphan] {
        fs::create_dir_all(folder).unwrap();
        fs::write(folder.join("Film.de.srt"), SRT_DE).unwrap();
    }
    // A loose file in the root is no folder of copies and stays.
    fs::write(root.join("note.txt"), "x").unwrap();

    assert_eq!(
        external::remove_orphans(&root, std::slice::from_ref(&setup.film)),
        1
    );
    assert!(
        listed.join("Film.de.srt").is_file(),
        "the listed file keeps its copies"
    );
    assert!(!orphan.exists(), "the orphan went");
    assert!(root.join("note.txt").is_file());
    assert!(
        setup
            .film
            .with_file_name("Film (2020).de.forced.srt")
            .is_file(),
        "the user's files stay"
    );
    // Nothing left to do, and no folder at all is no error.
    assert_eq!(
        external::remove_orphans(&root, std::slice::from_ref(&setup.film)),
        0
    );
    assert_eq!(external::remove_orphans(&root.join("missing"), &[]), 0);
}

/// D231: after a restore that lost the file list, the copies are moved instead of deleted.
#[test]
fn copies_of_a_lost_file_list_are_set_aside() {
    let setup = setup("external-set-aside");
    let root = setup.store.root().to_path_buf();
    let aside = root.with_file_name("aside");
    let listed = external::folder_for(&root, &setup.film);
    let orphan = external::folder_for(&root, &setup.film.with_file_name("Gone (2001).mkv"));
    let name = orphan.file_name().unwrap().to_string_lossy().into_owned();
    for text in ["first", "second"] {
        for folder in [&listed, &orphan] {
            fs::create_dir_all(folder).unwrap();
            fs::write(folder.join("Film.de.srt"), text).unwrap();
        }
        let videos = std::slice::from_ref(&setup.film);
        assert_eq!(external::set_aside_orphans(&root, videos, &aside), 1);
        assert!(!orphan.exists());
        assert!(listed.join("Film.de.srt").is_file());
    }
    let text = |folder: String| fs::read_to_string(aside.join(folder).join("Film.de.srt")).unwrap();
    assert_eq!(text(name.clone()), "first", "the earlier one stays");
    assert_eq!(text(format!("{name} (2)")), "second");
}

/// The added subtitle `id` of the film, as stored with the file list.
/// A sync preselects audio in the subtitle's language, else the first kept track (D120). The
/// film has German 5.1 (1), English 5.1 (2) and German 2.0 (3); the subtitles are German (1000),
/// English (1001) and French (1002), plus its own English one (6).
#[test]
fn each_subtitle_preselects_audio_in_its_language() {
    let setup = setup("external-sync-audio");
    let (library, _) = Library::load(open(&setup.data)).unwrap();
    let library = Mutex::new(library);
    let added = library::lock(&library).add_pending(vec![setup.film.clone()]);
    analyse(&library, &setup, &added.to_analyze);

    let (_, proposal) = ready(&library::lock(&library), &setup.key);
    let audio = [1, 2, 3];
    let first_kept = proposal
        .tracks
        .iter()
        .find(|p| p.keep && audio.contains(&p.id))
        .map(|p| p.id);
    assert_ne!(first_kept, Some(2), "English must not come first anyway");
    let file = library::lock(&library)
        .snapshot()
        .files
        .into_iter()
        .find(|f| f.path == setup.key)
        .unwrap();
    let sync_audio = |id: u32| {
        file.facts
            .subtitles
            .iter()
            .find(|c| c.track == id)
            .unwrap()
            .sync_audio
    };
    assert_eq!(sync_audio(1001), Some(2), "English takes the English track");
    assert_eq!(sync_audio(6), Some(2), "for own subtitles too");
    let german = sync_audio(1000);
    assert!(german == Some(1) || german == Some(3), "{german:?}");
    assert_eq!(
        sync_audio(1002),
        first_kept,
        "no French audio: the first kept"
    );
    assert_ne!(sync_audio(1002), None);
}

fn added_subtitle(library: &Mutex<Library>, setup: &Setup, id: u32) -> external::ExternalSubtitle {
    library::lock(library)
        .externals_of(&setup.key)
        .unwrap()
        .0
        .into_iter()
        .find(|e| e.id == id)
        .unwrap()
}

/// Why "Restore original" cannot work on the added subtitle `id`, as the window gets it (D103).
fn restore_reason(library: &Mutex<Library>, setup: &Setup, id: u32) -> Option<String> {
    let file = library::lock(library)
        .snapshot()
        .files
        .into_iter()
        .find(|f| f.path == setup.key)
        .unwrap();
    file.facts
        .subtitles
        .into_iter()
        .find(|c| c.track == id)
        .unwrap()
        .restore_blocked
}

fn copy_path(subtitle: &external::ExternalSubtitle) -> PathBuf {
    PathBuf::from(&subtitle.track.external.as_ref().unwrap().path)
}

/// The French subtitle (Windows-1252) of the setup, added to the film.
fn french(library: &Mutex<Library>, setup: &Setup) -> external::ExternalSubtitle {
    library::lock(library)
        .externals_of(&setup.key)
        .unwrap()
        .0
        .into_iter()
        .find(|e| e.track.external.as_ref().unwrap().file_name == "Film (2020).fr.srt")
        .unwrap()
}

/// "Restore original" (D103): after HI removal or a sync rewrote Muxo's copy, it is put back as
/// it was added, with its character set and cue count, and counts as unchanged again.
#[test]
fn restoring_puts_the_subtitle_back_as_it_was_added() {
    let setup = setup("external-restore");
    let (library, _) = Library::load(open(&setup.data)).unwrap();
    let library = Mutex::new(library);
    let added = library::lock(&library).add_pending(vec![setup.film.clone()]);
    analyse(&library, &setup, &added.to_analyze);

    let first = french(&library, &setup);
    let id = first.id;
    let copy = copy_path(&first);
    assert_eq!(fs::read(external::backup_of(&copy)).unwrap(), SRT_FR_1252);
    assert!(!first.changed);
    assert_eq!(
        first.track.external.as_ref().unwrap().charset.as_deref(),
        Some("windows-1252")
    );
    assert_eq!(
        restore_reason(&library, &setup, id).as_deref(),
        Some("Unchanged since it was added.")
    );

    // A sync rewrote it as UTF-8 with a cue more.
    fs::write(
        &copy,
        "1\n00:00:02,000 --> 00:00:03,000\nGrüße aus Köln\n\n2\n00:00:05,000 --> 00:00:06,000\nNoch was\n",
    )
    .unwrap();
    library::lock(&library)
        .external_synced(&setup.key, id, 2)
        .unwrap();
    assert_eq!(restore_reason(&library, &setup, id), None);
    let synced = added_subtitle(&library, &setup, id);
    assert!(synced.changed);
    assert_eq!(synced.track.cues, Some(2));

    let restored = external::restore(&synced, None).unwrap();
    assert_eq!(
        restored,
        external::Restored {
            cues: 1,
            charset: Some("windows-1252".to_owned())
        }
    );
    library::lock(&library)
        .external_restored(&setup.key, id, restored)
        .unwrap();
    assert_eq!(fs::read(&copy).unwrap(), SRT_FR_1252);
    assert_eq!(added_subtitle(&library, &setup, id), first);
    assert_eq!(
        restore_reason(&library, &setup, id).as_deref(),
        Some("Unchanged since it was added.")
    );

    // So it stays across a restart.
    drop(library);
    let (library, _) = Library::load(open(&setup.data)).unwrap();
    let library = Mutex::new(library);
    assert_eq!(added_subtitle(&library, &setup, id), first);
}

/// A subtitle added before Muxo kept one (no `changed`, no backup) comes back from the user's
/// file, which is then kept; with neither there is nothing to restore, and the copy stays.
#[test]
fn a_subtitle_added_before_is_restored_from_the_users_file_while_it_is_there() {
    let setup = setup("external-restore-before");
    let (library, _) = Library::load(open(&setup.data)).unwrap();
    let library = Mutex::new(library);
    let added = library::lock(&library).add_pending(vec![setup.film.clone()]);
    analyse(&library, &setup, &added.to_analyze);

    let mut stored = serde_json::to_value(french(&library, &setup)).unwrap();
    stored.as_object_mut().unwrap().remove("changed");
    let before: external::ExternalSubtitle = serde_json::from_value(stored).unwrap();
    assert!(before.changed, "may have been changed");
    let copy = copy_path(&before);
    let backup = external::backup_of(&copy);
    fs::remove_file(&backup).unwrap();
    fs::write(&copy, b"changed").unwrap();
    assert_eq!(before.restore_blocked(), None);
    external::restore(&before, None).unwrap();
    assert_eq!(fs::read(&copy).unwrap(), SRT_FR_1252);
    assert_eq!(fs::read(&backup).unwrap(), SRT_FR_1252, "kept from now on");

    // Neither kept nor there: blocked with the reason, the copy stays as it is.
    fs::remove_file(&backup).unwrap();
    fs::remove_file(setup.film.with_file_name("Film (2020).fr.srt")).unwrap();
    fs::write(&copy, b"changed again").unwrap();
    let reason = before.restore_blocked().unwrap();
    assert!(
        reason.starts_with("Muxo kept no original of it"),
        "{reason}"
    );
    assert!(matches!(
        external::restore(&before, None),
        Err(muxo_core::AppError::InvalidState(_))
    ));
    assert_eq!(fs::read(&copy).unwrap(), b"changed again");

    // Removing the subtitle takes what was kept along.
    fs::write(&backup, SRT_FR_1252).unwrap();
    external::remove_copy(&before);
    assert!(!copy.exists() && !backup.exists());
}

/// "Shift" by hand (D104): the copy moves, as UTF-8, counts as changed, and "Restore original"
/// brings it back; a preview for mpv goes to its own file and leaves the copy alone.
#[test]
fn a_shift_by_hand_changes_the_copy_and_restore_undoes_it() {
    use muxo_core::retime::{self, Retime};
    let setup = setup("external-retime");
    let (library, _) = Library::load(open(&setup.data)).unwrap();
    let library = Mutex::new(library);
    let added = library::lock(&library).add_pending(vec![setup.film.clone()]);
    analyse(&library, &setup, &added.to_analyze);
    let first = french(&library, &setup);
    let copy = copy_path(&first);
    let charset = first.track.external.as_ref().unwrap().charset.clone();

    // The preview: its own file, moved; the copy as it was.
    let preview = setup.data.join("temp/subtitle-preview/film.srt");
    retime::write_preview(
        &copy,
        charset.as_deref(),
        Retime::Shift { ms: 1500 },
        &preview,
    )
    .unwrap();
    assert_eq!(
        fs::read_to_string(&preview).unwrap(),
        "1\n00:00:02,500 --> 00:00:03,500\nGrüße aus Köln\n"
    );
    assert_eq!(fs::read(&copy).unwrap(), SRT_FR_1252);

    // Applied: the copy moves (earlier, stopping at 0), is UTF-8 and counts as changed.
    let cues = retime::retime_copy(&copy, charset.as_deref(), Retime::Shift { ms: -1500 }).unwrap();
    assert_eq!(cues, 1);
    library::lock(&library)
        .external_synced(&setup.key, first.id, cues)
        .unwrap();
    assert_eq!(
        fs::read_to_string(&copy).unwrap(),
        "1\n00:00:00,000 --> 00:00:00,500\nGrüße aus Köln\n"
    );
    assert_eq!(restore_reason(&library, &setup, first.id), None);

    let restored = external::restore(&added_subtitle(&library, &setup, first.id), None).unwrap();
    library::lock(&library)
        .external_restored(&setup.key, first.id, restored)
        .unwrap();
    assert_eq!(fs::read(&copy).unwrap(), SRT_FR_1252);
    assert_eq!(added_subtitle(&library, &setup, first.id), first);
}

/// Two subtitles of the same name get two copies: the second takes "name (2)", reserved first, and
/// the first copy stays as it was (DS B8).
#[test]
fn a_second_subtitle_of_the_same_name_never_replaces_the_first_copy() {
    let setup = setup("external-same-name");
    let mkvmerge = mkvmerge_path();
    let second_text = SRT_DE.replace("Hallo", "Servus");
    let mut copies = Vec::new();
    for (folder, text, id) in [("one", SRT_DE, 1000), ("two", second_text.as_str(), 1001)] {
        let folder = setup.data.with_file_name(folder);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("A.de.srt"), text).unwrap();
        let added = external::import(
            &mkvmerge,
            setup.store.root(),
            &setup.film,
            &folder.join("A.de.srt"),
            id,
            None,
        )
        .unwrap();
        copies.push(added.copy().unwrap().to_path_buf());
    }
    let names: Vec<_> = copies
        .iter()
        .map(|c| c.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["A.de.srt", "A.de (2).srt"]);
    assert_eq!(fs::read_to_string(&copies[0]).unwrap(), SRT_DE);
    assert_eq!(fs::read_to_string(&copies[1]).unwrap(), second_text);
}

/// DS B4 (D34 addendum): two subtitles read at the same time get the same next ID, as the list is
/// not held while the copy is read. Both stay, the second on the next free ID; one whose user file
/// is added already comes back, and adding it on its own fails and deletes its copy.
#[test]
fn subtitles_added_at_the_same_time_both_stay() {
    let setup = setup("external-same-time");
    let (library, _) = Library::load(open(&setup.data)).unwrap();
    let library = Mutex::new(library);
    let added = library::lock(&library).add_pending(vec![setup.film.clone()]);
    analyse(&library, &setup, &added.to_analyze);
    let extra = setup.data.with_file_name("extra");
    fs::create_dir_all(&extra).unwrap();
    fs::write(extra.join("A.de.srt"), SRT_DE).unwrap();
    fs::write(extra.join("B.en.srt"), SRT_DE).unwrap();
    let mkvmerge = mkvmerge_path();
    let import = |name: &str, id: u32| {
        external::import(
            &mkvmerge,
            setup.store.root(),
            &setup.film,
            &extra.join(name),
            id,
            None,
        )
        .unwrap()
    };

    // The three subtitles next to the video took 1000 to 1002.
    let (_, next) = library::lock(&library).externals_of(&setup.key).unwrap();
    assert_eq!(next, 1003);
    let (a, b) = (import("A.de.srt", next), import("B.en.srt", next));
    for subtitle in [a, b] {
        let known = library::lock(&library)
            .add_external(&setup.key, vec![subtitle])
            .unwrap();
        assert!(known.is_empty());
    }
    let (tracks, _) = ready(&library::lock(&library), &setup.key);
    let ids: Vec<(u32, Option<&str>)> = external(&tracks)
        .iter()
        .map(|t| (t.id, t.language_ietf.as_deref()))
        .collect();
    assert_eq!(
        ids,
        [
            (1000, Some("de")),
            (1001, Some("en")),
            (1002, Some("fr")),
            (1003, Some("de")),
            (1004, Some("en")),
        ]
    );

    // A.de.srt once more: skipped and returned; on its own it fails and its copy goes.
    let again = import("A.de.srt", 1005);
    let copy = again.copy().unwrap().to_path_buf();
    assert!(copy.is_file());
    let known = library::lock(&library)
        .add_external(&setup.key, vec![again])
        .unwrap();
    assert_eq!(known.len(), 1);
    let refused = external::refuse_known(&known).unwrap_err().to_string();
    assert!(
        refused.contains("A.de.srt is added to this file already"),
        "{refused}"
    );
    assert!(!copy.exists());
    assert_eq!(
        external(&ready(&library::lock(&library), &setup.key).0).len(),
        5
    );
}

/// A tiny VobSub subtitle (D191): `<stem>.idx` and `<stem>.sub` in `folder` with two pictures of
/// 8×2 pixels, at 1 s and 3 s. Made here, as ffmpeg cannot turn text into pictures
/// (tests/fixtures/README.md); mkvmerge reads it as one "VobSub" track.
fn write_vobsub(folder: &Path, stem: &str) -> PathBuf {
    /// One subpicture unit: two empty lines (one per field), then the commands to show it with
    /// palette, transparency, area and where the lines are, and to hide it 100 ticks later.
    fn picture() -> Vec<u8> {
        let show: [u8; 24] = [
            0, 0, 0, 32,   // delay, next commands at 32
            0x01, // start showing
            0x03, 0x32, 0x10, // palette
            0x04, 0xff, 0xf0, // transparency
            0x05, 0, 0, 7, 0, 0, 1, // x 0..7, y 0..1
            0x06, 0, 4, 0, 6,    // lines of the two fields
            0xff, // end
        ];
        let hide: [u8; 6] = [0, 100, 0, 32, 0x02, 0xff];
        let mut unit = vec![0, 38, 0, 8, 0, 0, 0, 0];
        unit.extend_from_slice(&show);
        unit.extend_from_slice(&hide);
        unit
    }
    fn pts(p: u64) -> [u8; 5] {
        [
            (0x21 | ((p >> 29) & 0x0e)) as u8,
            ((p >> 22) & 0xff) as u8,
            (0x01 | ((p >> 14) & 0xfe)) as u8,
            ((p >> 7) & 0xff) as u8,
            (0x01 | ((p << 1) & 0xfe)) as u8,
        ]
    }
    /// One 2048-byte pack: pack header, private stream 1 with the unit, padding.
    fn pack(p: u64) -> Vec<u8> {
        let mut payload = vec![0x81, 0x80, 5];
        payload.extend_from_slice(&pts(p));
        payload.push(0x20);
        payload.extend(picture());
        let mut pack = vec![
            0, 0, 1, 0xba, 0x44, 0, 4, 0, 4, 1, 1, 0x89, 0xc3, 0xf8, 0, 0, 1, 0xbd,
        ];
        pack.extend_from_slice(&u16::try_from(payload.len()).unwrap().to_be_bytes());
        pack.extend(payload);
        let padding = 2048 - pack.len() - 6;
        pack.extend_from_slice(&[0, 0, 1, 0xbe]);
        pack.extend_from_slice(&u16::try_from(padding).unwrap().to_be_bytes());
        pack.resize(2048, 0xff);
        pack
    }
    let mut sub = pack(90_000);
    sub.extend(pack(270_000));
    fs::write(folder.join(format!("{stem}.sub")), sub).unwrap();
    let idx = folder.join(format!("{stem}.idx"));
    fs::write(
        &idx,
        "# VobSub index file, v7 (do not modify this line!)\nsize: 720x480\n\
         palette: 000000, ffffff, 808080, 000000, 000000, 000000, 000000, 000000, \
         000000, 000000, 000000, 000000, 000000, 000000, 000000, 000000\n\n\
         id: en, index: 0\n\
         timestamp: 00:00:01:000, filepos: 000000000\n\
         timestamp: 00:00:03:000, filepos: 000000800\n",
    )
    .unwrap();
    idx
}

/// D191: a VobSub index next to the video comes with its `.sub` (a lone index does not), both are
/// copied under one name, read without a character set, and the remux writes the pictures.
#[test]
fn a_vobsub_next_to_the_video_is_added_with_its_pictures_and_remuxed() {
    let setup = setup("external-vobsub");
    let media = setup.film.parent().unwrap().to_path_buf();
    write_vobsub(&media, "Film (2020).it.forced");
    fs::write(media.join("Film (2020).es.idx"), "no pictures next to it").unwrap();
    let (library, _) = Library::load(open(&setup.data)).unwrap();
    let library = Mutex::new(library);
    let added = library::lock(&library).add_pending(vec![setup.film.clone()]);
    analyse(&library, &setup, &added.to_analyze);

    let (tracks, _) = ready(&library::lock(&library), &setup.key);
    let added = external(&tracks);
    assert_eq!(added.len(), 4, "the lone .es.idx is not taken");
    let vobsub = added
        .iter()
        .find(|t| t.language_ietf.as_deref() == Some("it"))
        .unwrap();
    assert_eq!(vobsub.codec, "VobSub");
    assert!(vobsub.flags.forced);
    assert_eq!(vobsub.cues, Some(2));
    let source = vobsub.external.as_ref().unwrap();
    assert_eq!(source.charset, None, "pictures have no character set");
    let copy = PathBuf::from(&source.path);
    assert!(copy.starts_with(setup.store.root()));
    assert!(
        copy.with_extension("sub").is_file(),
        "the pictures came along"
    );
    let id = vobsub.id;

    library::lock(&library)
        .edit_track(&setup.key, id, TrackChange::Keep(Some(true)))
        .unwrap();
    let (tracks, proposal) = ready(&library::lock(&library), &setup.key);
    assert_eq!(remux::missing_external(&tracks, &proposal), None);
    let out = setup.data.join("out");
    fs::create_dir_all(&out).unwrap();
    let outcome = remux::remux_file(
        &RemuxRequest {
            mkvmerge: &mkvmerge_path(),
            source: &setup.film,
            tracks: &tracks,
            proposal: &proposal,
            output_dir: &out,
            name: "Film",
            partial: &out.join("Film.partial.mkv"),
        },
        None,
        |_| {},
    )
    .unwrap();
    assert_eq!(outcome.differences, Vec::<String>::new());
    let written = mkvmerge::identify(&mkvmerge_path(), Path::new(&outcome.output)).unwrap();
    assert!(
        written
            .iter()
            .any(|t| t.codec == "VobSub" && t.language_ietf.as_deref() == Some("it")),
        "{written:?}"
    );

    // Without its pictures the copy counts as missing, and the remux names it.
    fs::remove_file(copy.with_extension("sub")).unwrap();
    assert_eq!(
        remux::missing_external(&tracks, &proposal).as_deref(),
        Some("Film (2020).it.forced.idx")
    );
    // Removing it deletes both of Muxo's files, never the user's.
    write_vobsub(copy.parent().unwrap(), "Film (2020).it.forced");
    let removed = library::lock(&library)
        .remove_external(&setup.key, id)
        .unwrap();
    external::remove_copy(&removed);
    assert!(!copy.exists() && !copy.with_extension("sub").exists());
    assert!(media.join("Film (2020).it.forced.sub").is_file());
}

/// D191: an index without its pictures is refused with the reason; two indexes of one name keep
/// their `.sub` under the same numbered name; one in a zip takes the `.sub` from the zip.
#[test]
fn vobsub_copies_keep_index_and_pictures_together() {
    use std::io::Write;
    let setup = setup("external-vobsub-pair");
    let mkvmerge = mkvmerge_path();
    let lone = setup.data.with_file_name("lone");
    fs::create_dir_all(&lone).unwrap();
    fs::write(lone.join("A.de.idx"), "index only").unwrap();
    let refused = external::import(
        &mkvmerge,
        setup.store.root(),
        &setup.film,
        &lone.join("A.de.idx"),
        1000,
        None,
    )
    .unwrap_err();
    assert!(refused.to_string().contains("A.de.sub"), "{refused}");
    assert!(
        !external::folder_for(setup.store.root(), &setup.film).exists(),
        "nothing is left behind"
    );

    let mut copies = Vec::new();
    for (folder, id) in [("one", 1000), ("two", 1001)] {
        let folder = setup.data.with_file_name(folder);
        fs::create_dir_all(&folder).unwrap();
        let idx = write_vobsub(&folder, "A.de");
        let added =
            external::import(&mkvmerge, setup.store.root(), &setup.film, &idx, id, None).unwrap();
        copies.push(added.copy().unwrap().to_path_buf());
    }
    let names: Vec<_> = copies
        .iter()
        .map(|c| c.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["A.de.idx", "A.de (2).idx"]);
    assert!(copies.iter().all(|c| c.with_extension("sub").is_file()));

    let packed = setup.data.with_file_name("packed");
    fs::create_dir_all(&packed).unwrap();
    write_vobsub(&packed, "Film (2020).nl");
    let zip_path = packed.join("subs.zip");
    let mut zip = zip::ZipWriter::new(fs::File::create(&zip_path).unwrap());
    for ext in ["idx", "sub"] {
        zip.start_file(
            format!("VobSub/Film (2020).nl.{ext}"),
            zip::write::SimpleFileOptions::default(),
        )
        .unwrap();
        zip.write_all(&fs::read(packed.join(format!("Film (2020).nl.{ext}"))).unwrap())
            .unwrap();
    }
    zip.finish().unwrap();
    let in_zip = zip_path.join("VobSub").join("Film (2020).nl.idx");
    let added = external::import(
        &mkvmerge,
        setup.store.root(),
        &setup.film,
        &in_zip,
        1002,
        None,
    )
    .unwrap();
    assert_eq!(added.track.codec, "VobSub");
    assert_eq!(added.track.language_ietf.as_deref(), Some("nl"));
    assert!(added.copy().unwrap().with_extension("sub").is_file());
}
