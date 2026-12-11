//! Settings of MVP 7a (D30): the folders chosen for the tools and the TMDB limits, checked and
//! kept across a restart.

// Helpers outside #[test] functions fail the test by panicking too (D20).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use muxo_core::audio_play::Hear;
use muxo_core::db::Db;
use muxo_core::settings::{
    AudioSyncLook, GroupList, ManualSyncMode, MpvPlacement, Settings, SpeechFromOpen, SpeechMode,
    SubtitleTools, SubtitleToolsTab, WaveFill, WaveShape,
};
use muxo_core::tmdb::TmdbLimits;
use muxo_core::tools::ToolPackage;
use muxo_core::{AppError, mkvmerge, platform};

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

fn open(dir: &Path) -> Arc<Db> {
    Arc::new(Db::open_in(&dir.join("data")).unwrap())
}

/// The folder that holds the MKVToolNix programs the tests use.
fn mkvtoolnix_folder() -> PathBuf {
    platform::find_tool(&mkvmerge::TOOL, &[repo_root()])
        .unwrap_or_else(|e| panic!("The settings tests need mkvmerge: {e}"))
        .parent()
        .unwrap()
        .to_path_buf()
}

fn message(result: Result<impl std::fmt::Debug, AppError>) -> String {
    match result {
        Err(AppError::InvalidInput(message)) => message,
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}

#[test]
fn a_tool_folder_must_hold_the_programs_and_survives_a_restart() {
    let dir = TempDir::new("settings-tool-folder");
    let empty = dir.0.join("empty");
    fs::create_dir_all(&empty).unwrap();
    let mut settings = Settings::load(open(&dir.0)).unwrap();
    assert_eq!(settings.tool_folders().mkvtoolnix, None);

    for refused in [
        "",
        "relative/folder",
        &dir.0.join("missing").to_string_lossy(),
    ] {
        message(settings.set_tool_folder(ToolPackage::MkvToolNix, Some(refused)));
    }
    let missing =
        message(settings.set_tool_folder(ToolPackage::MkvToolNix, Some(&empty.to_string_lossy())));
    assert!(missing.contains("mkvpropedit"), "{missing}");
    assert_eq!(
        settings.tool_folders().mkvtoolnix,
        None,
        "refused input changes nothing"
    );

    let folder = mkvtoolnix_folder();
    let folders = settings
        .set_tool_folder(
            ToolPackage::MkvToolNix,
            Some(&format!(" {} ", folder.display())),
        )
        .unwrap();
    assert_eq!(
        folders.mkvtoolnix,
        Some(folder.to_string_lossy().into_owned())
    );
    assert_eq!(folders.ffmpeg, None);
    drop(settings);

    let mut settings = Settings::load(open(&dir.0)).unwrap();
    assert_eq!(
        settings.tool_folders().mkvtoolnix,
        Some(folder.to_string_lossy().into_owned())
    );
    settings
        .set_tool_folder(ToolPackage::MkvToolNix, None)
        .unwrap();
    drop(settings);
    let settings = Settings::load(open(&dir.0)).unwrap();
    assert_eq!(
        settings.tool_folders().mkvtoolnix,
        None,
        "back to the automatic search"
    );
}

#[test]
fn an_ffmpeg_folder_without_its_bin_is_refused_with_a_tip() {
    let dir = TempDir::new("settings-ffmpeg-bin");
    let bin = dir.0.join("ffmpeg").join("bin");
    fs::create_dir_all(&bin).unwrap();
    for name in ["ffprobe", "ffmpeg"] {
        fs::write(bin.join(platform::executable_name(name)), b"").unwrap();
    }
    let mut settings = Settings::in_memory();
    let refused = message(settings.set_tool_folder(
        ToolPackage::Ffmpeg,
        Some(&dir.0.join("ffmpeg").to_string_lossy()),
    ));
    assert!(refused.contains(&bin.display().to_string()), "{refused}");
    // The bin folder itself is taken (the programs are only looked for here, not run).
    let folders = settings
        .set_tool_folder(ToolPackage::Ffmpeg, Some(&bin.to_string_lossy()))
        .unwrap();
    assert_eq!(folders.ffmpeg, Some(bin.to_string_lossy().into_owned()));
}

#[test]
fn tmdb_limits_are_checked_and_survive_a_restart() {
    let dir = TempDir::new("settings-tmdb-limits");
    let mut settings = Settings::load(open(&dir.0)).unwrap();
    assert_eq!(settings.tmdb_limits(), TmdbLimits::default());

    let base = TmdbLimits::default();
    for refused in [
        TmdbLimits {
            match_days: 0,
            ..base
        },
        TmdbLimits {
            match_days: 366,
            ..base
        },
        TmdbLimits {
            not_found_days: 31,
            ..base
        },
        TmdbLimits {
            requests_per_second: 0,
            ..base
        },
        TmdbLimits {
            requests_per_second: 21,
            ..base
        },
    ] {
        message(settings.set_tmdb_limits(refused));
    }
    assert_eq!(
        settings.tmdb_limits(),
        base,
        "refused input changes nothing"
    );

    let chosen = TmdbLimits {
        match_days: 7,
        not_found_days: 0,
        requests_per_second: 5,
    };
    assert_eq!(settings.set_tmdb_limits(chosen).unwrap(), chosen);
    drop(settings);
    assert_eq!(Settings::load(open(&dir.0)).unwrap().tmdb_limits(), chosen);

    // A saved value out of range (e.g. edited by hand) counts as not set.
    open(&dir.0)
        .write(|t| {
            t.execute(
                "UPDATE settings SET value = ?1 WHERE key = 'tmdb_limits'",
                [r#"{"matchDays":999,"notFoundDays":1,"requestsPerSecond":10}"#],
            )
        })
        .unwrap();
    assert_eq!(Settings::load(open(&dir.0)).unwrap().tmdb_limits(), base);
}

#[test]
fn exclusions_start_with_the_defaults_and_survive_a_restart() {
    use muxo_core::scan::Exclusions;
    let dir = TempDir::new("settings-exclusions");
    let mut settings = Settings::load(open(&dir.0)).unwrap();
    assert_eq!(settings.exclusions(), &Exclusions::default());
    assert!(
        !settings
            .exclusions()
            .folders
            .iter()
            .any(|f| f == "Specials")
    );

    let kept = settings
        .set_exclusions(&Exclusions {
            folders: vec![" Specials ".into(), "specials".into()],
            files: Vec::new(),
        })
        .unwrap();
    assert_eq!(kept.folders, vec!["Specials".to_owned()]);
    message(settings.set_exclusions(&Exclusions {
        folders: vec!["a/b".into()],
        files: Vec::new(),
    }));
    assert_eq!(
        settings.exclusions(),
        &kept,
        "refused input changes nothing"
    );
    drop(settings);
    assert_eq!(Settings::load(open(&dir.0)).unwrap().exclusions(), &kept);
}

#[test]
fn appearance_and_window_survive_a_restart() {
    use muxo_core::settings::{
        Appearance, ColorScheme, CustomFont, CustomLook, CustomPills, CustomRadius, FlagStyle,
        RemovedTracks, Theme,
    };
    use muxo_core::window_state::WindowState;
    let dir = TempDir::new("settings-appearance");
    let mut settings = Settings::load(open(&dir.0)).unwrap();
    assert_eq!(settings.appearance(), Appearance::default());
    assert_eq!(settings.appearance().theme, Theme::System);
    assert_eq!(settings.appearance().scheme, ColorScheme::Default);
    assert_eq!(
        settings.appearance().custom,
        CustomLook {
            on: false,
            base: ColorScheme::Default,
            font: CustomFont::System,
            radius: CustomRadius::Scheme,
            pills: CustomPills::Round,
        }
    );
    assert_eq!(
        settings.appearance().removed_tracks,
        RemovedTracks::Expanded
    );
    assert_eq!(settings.appearance().flag_style, FlagStyle::Letters);
    assert_eq!(settings.appearance().zoom, 100);
    assert!(
        settings.appearance().highlight_links,
        "link targets framed by default (D80)"
    );
    assert!(
        settings.appearance().animations,
        "changes animated by default (D99)"
    );
    assert!(
        settings.appearance().confirm_removal,
        "removing asks first by default (D118)"
    );
    assert_eq!(settings.window(), None);

    let look = Appearance {
        theme: Theme::Dark,
        scheme: ColorScheme::TokyoNight,
        custom: CustomLook {
            on: true,
            base: ColorScheme::Nord,
            font: CustomFont::CascadiaMono,
            radius: CustomRadius::Square,
            pills: CustomPills::Corners,
        },
        zoom: 115,
        removed_tracks: RemovedTracks::Collapsed,
        flag_style: FlagStyle::Words,
        highlight_links: false,
        animations: false,
        confirm_removal: false,
    };
    settings.set_appearance(look).unwrap();

    // A zoom outside 70 to 130 % is refused and nothing is saved (D78); the limits themselves go.
    for zoom in [69, 131, 0] {
        assert!(matches!(
            settings.set_appearance(Appearance { zoom, ..look }),
            Err(AppError::InvalidInput(_))
        ));
        assert_eq!(settings.appearance(), look);
    }
    for zoom in [70, 130] {
        assert_eq!(
            settings
                .set_appearance(Appearance { zoom, ..look })
                .unwrap()
                .zoom,
            zoom
        );
    }
    settings.set_appearance(look).unwrap();
    let window = WindowState {
        x: -1200,
        y: 40,
        width: 1300,
        height: 700,
        maximized: true,
        on_top: true,
    };
    settings.set_window(window).unwrap();
    drop(settings);

    let settings = Settings::load(open(&dir.0)).unwrap();
    assert_eq!(settings.appearance(), look);
    assert_eq!(settings.window(), Some(window));

    // The ids are the ones the page uses as the class `theme-<id>` and in `data-font` (D77).
    assert_eq!(
        serde_json::to_string(&ColorScheme::TokyoNight).unwrap(),
        r#""tokyo-night""#
    );
    assert_eq!(
        serde_json::to_string(&CustomFont::CascadiaMono).unwrap(),
        r#""cascadia-mono""#
    );

    // A look saved before the flag style (D42), the colour scheme (D76), the custom look (D77),
    // the zoom (D78), the link frames (D80), the animations (D99) and the questions before removing
    // (D118) keeps its values, shows letters and the default colours, custom off, 100 %, link
    // targets framed, changes animated, and asks before removing.
    open(&dir.0)
        .write(|t| {
            t.execute(
                "UPDATE settings SET value = ?1 WHERE key = 'appearance'",
                [r#"{"theme":"dark","removedTracks":"collapsed"}"#],
            )
        })
        .unwrap();
    assert_eq!(
        Settings::load(open(&dir.0)).unwrap().appearance(),
        Appearance {
            theme: Theme::Dark,
            scheme: ColorScheme::Default,
            custom: CustomLook::default(),
            zoom: 100,
            removed_tracks: RemovedTracks::Collapsed,
            flag_style: FlagStyle::Letters,
            highlight_links: true,
            animations: true,
            confirm_removal: true,
        }
    );

    // A zoom out of range in the database (edited, or limits narrowed later) shows 100 %, the
    // rest of the look stays (D78).
    open(&dir.0)
        .write(|t| {
            t.execute(
                "UPDATE settings SET value = ?1 WHERE key = 'appearance'",
                [r#"{"theme":"dark","zoom":150,"removedTracks":"collapsed"}"#],
            )
        })
        .unwrap();
    let loaded = Settings::load(open(&dir.0)).unwrap().appearance();
    assert_eq!((loaded.theme, loaded.zoom), (Theme::Dark, 100));

    // A value from a newer or broken version counts as the default: a theme, a scheme (D76) or
    // a value of the custom look (D77).
    for stored in [
        r#"{"theme":"sepia","removedTracks":"collapsed"}"#,
        r#"{"theme":"dark","scheme":"sepia","removedTracks":"collapsed"}"#,
        r#"{"theme":"dark","custom":{"on":true,"base":"nord","font":"comic-sans","radius":"square","pills":"round"},"removedTracks":"collapsed"}"#,
    ] {
        open(&dir.0)
            .write(|t| {
                t.execute(
                    "UPDATE settings SET value = ?1 WHERE key = 'appearance'",
                    [stored],
                )
            })
            .unwrap();
        assert_eq!(
            Settings::load(open(&dir.0)).unwrap().appearance(),
            Appearance::default(),
            "{stored}"
        );
    }
}

#[test]
fn the_log_level_survives_a_restart() {
    use muxo_core::logging::LogLevel;
    let dir = TempDir::new("settings-log-level");
    let mut settings = Settings::load(open(&dir.0)).unwrap();
    assert_eq!(settings.log_level(), LogLevel::Info);
    assert_eq!(
        settings.set_log_level(LogLevel::Debug).unwrap(),
        LogLevel::Debug
    );
    drop(settings);
    assert_eq!(
        Settings::load(open(&dir.0)).unwrap().log_level(),
        LogLevel::Debug
    );
}

#[test]
fn the_kept_decoded_audio_is_20_gb_by_default_within_its_bounds_and_survives_a_restart() {
    let dir = TempDir::new("settings-decoded-audio");
    let mut settings = Settings::load(open(&dir.0)).unwrap();
    assert_eq!(settings.decoded_audio_gb(), 20);
    assert_eq!(Settings::in_memory().decoded_audio_gb(), 20);
    assert_eq!(settings.set_decoded_audio_gb(0).unwrap(), 1);
    assert_eq!(settings.set_decoded_audio_gb(9999).unwrap(), 500);
    assert_eq!(settings.set_decoded_audio_gb(64).unwrap(), 64);
    drop(settings);
    assert_eq!(Settings::load(open(&dir.0)).unwrap().decoded_audio_gb(), 64);
}

#[test]
fn a_stored_decoded_audio_limit_out_of_bounds_or_unreadable_is_checked() {
    for (i, (stored, read)) in [("0", 1), ("100000", 500), (r#""lots""#, 20), ("-3", 20)]
        .into_iter()
        .enumerate()
    {
        let dir = TempDir::new(&format!("settings-decoded-audio-stored-{i}"));
        let db = open(&dir.0);
        db.write(|c| {
            c.execute(
                "INSERT INTO settings (key, value) VALUES ('audio_sync_decoded_gb', ?1)",
                [stored],
            )
        })
        .unwrap();
        assert_eq!(
            Settings::load(db).unwrap().decoded_audio_gb(),
            read,
            "{stored}"
        );
    }
}

#[test]
fn keep_awake_is_on_by_default_and_survives_a_restart() {
    let dir = TempDir::new("settings-keep-awake");
    let mut settings = Settings::load(open(&dir.0)).unwrap();
    assert!(settings.keep_awake());
    assert!(Settings::in_memory().keep_awake());
    assert!(!settings.set_keep_awake(false).unwrap());
    drop(settings);
    assert!(!Settings::load(open(&dir.0)).unwrap().keep_awake());
}

#[test]
fn online_subtitles_start_on_subdl_with_the_hash_and_survive_a_restart() {
    use muxo_core::settings::OnlineSubtitles;
    use muxo_core::subdl::OnlineSource;
    let dir = TempDir::new("settings-online-subtitles");
    let mut settings = Settings::load(open(&dir.0)).unwrap();
    let start = settings.online_subtitles();
    assert_eq!(start.sources, [OnlineSource::Subdl]);
    assert!(start.send_moviehash);
    assert!(Settings::in_memory().online_subtitles().send_moviehash);
    let chosen = OnlineSubtitles {
        sources: vec![
            OnlineSource::Jimaku,
            OnlineSource::Subdl,
            OnlineSource::Jimaku,
        ],
        send_moviehash: false,
    };
    let saved = settings.set_online_subtitles(chosen).unwrap();
    assert_eq!(
        saved.sources,
        [OnlineSource::Subdl, OnlineSource::Jimaku],
        "each service once, in the tab's order"
    );
    let none = settings
        .set_online_subtitles(OnlineSubtitles {
            sources: Vec::new(),
            send_moviehash: false,
        })
        .unwrap();
    assert_eq!(none.sources, [OnlineSource::Subdl], "never none");
    let chosen = settings.set_online_subtitles(saved).unwrap();
    drop(settings);
    assert_eq!(
        Settings::load(open(&dir.0)).unwrap().online_subtitles(),
        chosen
    );
}

#[test]
fn online_subtitles_saved_by_earlier_builds_become_the_services_chosen() {
    use muxo_core::settings::online_subtitles_from_stored as read;
    use muxo_core::subdl::OnlineSource::{Jimaku, OpenSubtitles, SubSource, Subdl};
    let sources = |json: &str| read(json).unwrap().sources;
    // D187: one service.
    let before = read(r#"{"source":"openSubtitles","sendMoviehash":false}"#).unwrap();
    assert_eq!(before.sources, [OpenSubtitles]);
    assert!(!before.send_moviehash);
    // D190/D196: "All" offered but not chosen keeps the one service.
    assert_eq!(
        sources(r#"{"source":"subSource","combined":true,"both":false,"allSources":[]}"#),
        [SubSource]
    );
    // "All" chosen: its services, or every service when none were picked.
    assert_eq!(
        sources(
            r#"{"source":"subdl","combined":true,"both":true,"allSources":["jimaku","subdl"]}"#
        ),
        [Subdl, Jimaku]
    );
    assert_eq!(
        sources(r#"{"source":"subdl","combined":true,"both":true,"allSources":[]}"#),
        [Subdl, OpenSubtitles, SubSource, Jimaku]
    );
    // D199 itself.
    assert_eq!(
        sources(r#"{"sources":["jimaku"],"sendMoviehash":true}"#),
        [Jimaku]
    );
}

#[test]
fn the_update_search_is_on_by_default_and_survives_a_restart() {
    use muxo_core::app_update::AppUpdateState;
    let dir = TempDir::new("settings-app-update");
    let mut settings = Settings::load(open(&dir.0)).unwrap();
    assert_eq!(settings.app_update(), AppUpdateState::default());
    assert!(settings.app_update().check_at_start);
    assert!(Settings::in_memory().app_update().check_at_start);
    let searched = AppUpdateState {
        check_at_start: false,
        checked_at: Some(1_765_000_000.5),
        latest: Some("0.8.0".to_owned()),
        error: Some("api.github.com does not answer.".to_owned()),
    };
    assert_eq!(settings.set_app_update(searched.clone()).unwrap(), searched);
    drop(settings);
    assert_eq!(Settings::load(open(&dir.0)).unwrap().app_update(), searched);
}

#[test]
fn the_action_after_the_jobs_is_nothing_by_default_and_survives_a_restart() {
    use muxo_core::power::AfterJobs;
    let dir = TempDir::new("settings-after-jobs");
    let mut settings = Settings::load(open(&dir.0)).unwrap();
    assert_eq!(settings.after_jobs(), AfterJobs::Nothing);
    assert_eq!(Settings::in_memory().after_jobs(), AfterJobs::Nothing);
    assert_eq!(
        settings.set_after_jobs(AfterJobs::Hibernate).unwrap(),
        AfterJobs::Hibernate
    );
    drop(settings);
    assert_eq!(
        Settings::load(open(&dir.0)).unwrap().after_jobs(),
        AfterJobs::Hibernate
    );
}

#[test]
fn the_server_after_the_jobs_is_none_by_default_and_survives_a_restart() {
    let dir = TempDir::new("settings-after-jobs-server");
    let mut settings = Settings::load(open(&dir.0)).unwrap();
    assert_eq!(settings.after_jobs_server(), None);
    assert_eq!(settings.set_after_jobs_server(Some(3)).unwrap(), Some(3));
    drop(settings);
    let mut settings = Settings::load(open(&dir.0)).unwrap();
    assert_eq!(settings.after_jobs_server(), Some(3));
    assert_eq!(settings.set_after_jobs_server(None).unwrap(), None);
    drop(settings);
    assert_eq!(
        Settings::load(open(&dir.0)).unwrap().after_jobs_server(),
        None
    );
}

#[test]
fn folded_profiles_are_tidied_and_survive_a_restart() {
    let dir = TempDir::new("settings-collapsed-profiles");
    let mut settings = Settings::load(open(&dir.0)).unwrap();
    assert!(
        settings.collapsed_profiles().is_empty(),
        "all open until folded"
    );
    let names = |list: &[&str]| list.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>();
    let kept = settings
        .set_collapsed_profiles(names(&[
            " English original ",
            "",
            "ENGLISH ORIGINAL",
            "Anime",
        ]))
        .unwrap();
    assert_eq!(kept, names(&["English original", "Anime"]));
    drop(settings);
    let settings = Settings::load(open(&dir.0)).unwrap();
    assert_eq!(
        settings.collapsed_profiles(),
        names(&["English original", "Anime"])
    );
}

#[test]
fn collapsed_groups_are_tidied_and_survive_a_restart() {
    let dir = TempDir::new("settings-collapsed-groups");
    let mut settings = Settings::load(open(&dir.0)).unwrap();
    assert!(
        settings.collapsed_groups(GroupList::Files).is_empty(),
        "all open until collapsed"
    );
    let ids = |list: &[&str]| list.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>();
    let kept = settings
        .set_collapsed_groups(
            GroupList::Files,
            ids(&[
                "series:home for christmas",
                " season:home for christmas:2 ",
                "",
                "series:home for christmas",
                "movies",
            ]),
        )
        .unwrap();
    let expected = ids(&[
        "series:home for christmas",
        "season:home for christmas:2",
        "movies",
    ]);
    assert_eq!(kept, expected);
    drop(settings);
    let settings = Settings::load(open(&dir.0)).unwrap();
    assert_eq!(settings.collapsed_groups(GroupList::Files), expected);
}

/// Each grouped list keeps its own collapsed sections (D160 addendum): collapsing a series on the
/// Online subtitles tab leaves it open in Main, and Main keeps the state it saved before there
/// were two lists (key `collapsed_groups`).
#[test]
fn each_grouped_list_keeps_its_own_collapsed_sections() {
    let dir = TempDir::new("settings-collapsed-lists");
    // The table first, then the value as a build before the Online list saved it.
    drop(Settings::load(open(&dir.0)).unwrap());
    let db = open(&dir.0);
    db.write(|c| {
        c.execute(
            "INSERT INTO settings (key, value) VALUES ('collapsed_groups', '[\"movies\"]')",
            [],
        )
        .map(|_| ())
    })
    .unwrap();
    let mut settings = Settings::load(db).unwrap();
    let ids = |list: &[&str]| list.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        settings.collapsed_groups(GroupList::Files),
        ids(&["movies"])
    );
    assert!(
        settings
            .collapsed_groups(GroupList::OnlineSubtitles)
            .is_empty()
    );

    settings
        .set_collapsed_groups(GroupList::OnlineSubtitles, ids(&["series:dark"]))
        .unwrap();
    assert_eq!(
        settings.collapsed_groups(GroupList::Files),
        ids(&["movies"])
    );
    drop(settings);
    let settings = Settings::load(open(&dir.0)).unwrap();
    assert_eq!(
        settings.collapsed_groups(GroupList::Files),
        ids(&["movies"])
    );
    assert_eq!(
        settings.collapsed_groups(GroupList::OnlineSubtitles),
        ids(&["series:dark"])
    );
    assert!(
        settings.collapsed_groups(GroupList::Subtitles).is_empty(),
        "the Subtitles tab has its own (UI audit P9)"
    );

    let mut settings = settings;
    settings
        .set_collapsed_groups(GroupList::Subtitles, ids(&["no-video", "movies"]))
        .unwrap();
    drop(settings);
    let settings = Settings::load(open(&dir.0)).unwrap();
    assert_eq!(
        settings.collapsed_groups(GroupList::Subtitles),
        ids(&["no-video", "movies"])
    );
    assert_eq!(
        settings.collapsed_groups(GroupList::Files),
        ids(&["movies"])
    );
    assert_eq!(
        settings.collapsed_groups(GroupList::OnlineSubtitles),
        ids(&["series:dark"])
    );
}

#[test]
fn the_playback_speed_is_checked_and_survives_a_restart() {
    let dir = TempDir::new("settings-speed");
    let mut settings = Settings::load(open(&dir.0)).unwrap();
    assert_eq!(settings.playback_speed(), 1.0, "normal speed until set");
    assert_eq!(settings.set_playback_speed(1.5).unwrap(), 1.5);
    assert!(message(settings.set_playback_speed(8.0)).contains("between"));
    assert_eq!(
        settings.playback_speed(),
        1.5,
        "a refused value changes nothing"
    );
    drop(settings);
    let settings = Settings::load(open(&dir.0)).unwrap();
    assert_eq!(settings.playback_speed(), 1.5);
}

#[test]
fn the_server_guide_is_open_until_folded_in_and_stays_so_after_a_restart() {
    let dir = TempDir::new("settings-server-guide");
    let mut settings = Settings::load(open(&dir.0)).unwrap();
    assert!(settings.server_guide_open(), "open until folded in");
    assert!(!settings.set_server_guide_open(false).unwrap());
    drop(settings);
    let mut settings = Settings::load(open(&dir.0)).unwrap();
    assert!(!settings.server_guide_open(), "folded in after a restart");
    assert!(settings.set_server_guide_open(true).unwrap());
    drop(settings);
    assert!(Settings::load(open(&dir.0)).unwrap().server_guide_open());
    assert!(Settings::in_memory().server_guide_open());
}

#[test]
fn speech_from_is_folded_in_until_opened_and_stays_so_after_a_restart() {
    let dir = TempDir::new("settings-speech-from");
    let mut settings = Settings::load(open(&dir.0)).unwrap();
    let closed = SpeechFromOpen {
        reference: false,
        other: false,
    };
    assert_eq!(
        settings.speech_from_open(),
        closed,
        "folded in until opened"
    );
    let reference_open = SpeechFromOpen {
        reference: true,
        other: false,
    };
    assert_eq!(
        settings.set_speech_from_open(reference_open).unwrap(),
        reference_open
    );
    drop(settings);
    assert_eq!(
        Settings::load(open(&dir.0)).unwrap().speech_from_open(),
        reference_open,
        "each side as it was after a restart"
    );
    assert_eq!(Settings::in_memory().speech_from_open(), closed);
}

#[test]
fn a_saved_speech_from_without_a_side_reads_that_side_as_folded_in() {
    let dir = TempDir::new("settings-speech-from-partial");
    let db = open(&dir.0);
    db.write(|c| {
        c.execute(
            "INSERT INTO settings (key, value) VALUES ('audio_sync_speech_open', ?1)",
            [r#"{"other":true}"#],
        )
    })
    .unwrap();
    assert_eq!(
        Settings::load(db).unwrap().speech_from_open(),
        SpeechFromOpen {
            reference: false,
            other: true,
        }
    );
}

/// Writes `value` as the stored look of the Audio sync dock and loads the settings.
fn look_stored_as(dir: &Path, value: &str) -> AudioSyncLook {
    let db = open(dir);
    db.write(|c| {
        c.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES ('audio_sync_look', ?1)",
            [value],
        )
    })
    .unwrap();
    Settings::load(db).unwrap().audio_sync_look()
}

#[test]
fn the_audio_sync_dock_keeps_its_look_across_a_restart() {
    let dir = TempDir::new("settings-audio-sync-look");
    let mut settings = Settings::load(open(&dir.0)).unwrap();
    let defaults = AudioSyncLook {
        height_percent: 300,
        reference_alpha: 90,
        other_alpha: 60,
        shape: WaveShape::Envelope,
        fill: WaveFill::Outline,
        speech: SpeechMode::Gray,
        hear: Hear::Both,
        ears: 50,
        looped: true,
        zoom_ms: None,
        settings_width: 400,
        chart_height: 250,
        chart_open: true,
        files_open: true,
    };
    assert_eq!(
        settings.audio_sync_look(),
        defaults,
        "the defaults until changed"
    );
    assert_eq!(Settings::in_memory().audio_sync_look(), defaults);
    let changed = AudioSyncLook {
        height_percent: 180,
        reference_alpha: 40,
        other_alpha: 100,
        shape: WaveShape::Peaks,
        fill: WaveFill::Filled,
        speech: SpeechMode::Off,
        hear: Hear::TrackToAdd,
        ears: 70,
        looped: false,
        zoom_ms: Some(10_000),
        settings_width: 520,
        chart_height: 180,
        chart_open: false,
        files_open: false,
    };
    assert_eq!(settings.set_audio_sync_look(changed).unwrap(), changed);
    drop(settings);
    assert_eq!(
        Settings::load(open(&dir.0)).unwrap().audio_sync_look(),
        changed,
        "all of it after a restart"
    );
}

#[test]
fn the_look_of_the_audio_sync_dock_is_kept_inside_its_limits_when_saved_and_loaded() {
    let dir = TempDir::new("settings-audio-sync-look-limits");
    let mut settings = Settings::load(open(&dir.0)).unwrap();
    let wild = AudioSyncLook {
        height_percent: 9999,
        reference_alpha: 250,
        other_alpha: 101,
        ears: 200,
        zoom_ms: Some(5),
        settings_width: 2000,
        chart_height: 9000,
        ..AudioSyncLook::default()
    };
    let saved = settings.set_audio_sync_look(wild).unwrap();
    assert_eq!(
        (
            saved.height_percent,
            saved.reference_alpha,
            saved.other_alpha,
            saved.ears,
            saved.zoom_ms,
            saved.settings_width,
            saved.chart_height
        ),
        (500, 100, 100, 100, Some(2000), 640, 600)
    );
    drop(settings);
    let low = look_stored_as(&dir.0, r#"{"heightPercent":37,"otherAlpha":0}"#);
    assert_eq!(
        (low.height_percent, low.other_alpha),
        (100, 0),
        "height raised to 100"
    );
    let between = look_stored_as(&dir.0, r#"{"heightPercent":234}"#);
    assert_eq!(between.height_percent, 230, "on a step of 10");
    let small = look_stored_as(&dir.0, r#"{"settingsWidth":12,"chartHeight":3}"#);
    assert_eq!(
        (small.settings_width, small.chart_height),
        (320, 100),
        "the settings and the chart raised to their least size (D175)"
    );
}

#[test]
fn a_stored_look_with_a_field_missing_or_unreadable_gives_the_defaults_for_it_or_all() {
    let dir = TempDir::new("settings-audio-sync-look-stored");
    let partial = look_stored_as(&dir.0, r#"{"zoomMs":30000,"hear":"reference"}"#);
    assert_eq!(
        partial,
        AudioSyncLook {
            zoom_ms: Some(30_000),
            hear: Hear::Reference,
            ..AudioSyncLook::default()
        },
        "a missing field has its default"
    );
    let before_d175 = look_stored_as(&dir.0, r#"{"heightPercent":200,"looped":false}"#);
    assert_eq!(
        (
            before_d175.settings_width,
            before_d175.chart_height,
            before_d175.chart_open,
            before_d175.files_open
        ),
        (400, 250, true, true),
        "a look saved before D175 gets the default layout"
    );
    for unreadable in [
        r#"{"shape":"wiggly"}"#,
        r#"{"heightPercent":-5}"#,
        r#""a string""#,
    ] {
        assert_eq!(
            look_stored_as(&dir.0, unreadable),
            AudioSyncLook::default(),
            "{unreadable} starts Muxo with the defaults"
        );
    }
}

#[test]
fn the_hi_rules_survive_a_restart() {
    use muxo_core::subtitles::hi::HiRules;
    let dir = TempDir::new("settings-subtitles");
    let mut settings = Settings::load(open(&dir.0)).unwrap();
    assert_eq!(settings.hi_rules(), &HiRules::default());
    let rules = HiRules {
        between_question: true,
        custom_pair: true,
        custom_open: "#".to_owned(),
        custom_close: "#".to_owned(),
        ..HiRules::default()
    };
    settings.set_hi_rules(rules.clone()).unwrap();
    let too_long = HiRules {
        custom_open: "x".repeat(11),
        ..rules.clone()
    };
    assert!(message(settings.set_hi_rules(too_long)).contains("delimiter"));
    drop(settings);
    let settings = Settings::load(open(&dir.0)).unwrap();
    assert_eq!(settings.hi_rules(), &rules);
}

#[test]
fn the_window_starts_in_the_background_of_the_theme() {
    use muxo_core::settings::Theme;
    let (dark, light) = ([22, 22, 24], [255, 255, 255]);
    // A chosen theme wins over the system.
    assert_eq!(Theme::Dark.start_background(false), dark);
    assert_eq!(Theme::Light.start_background(true), light);
    // "System" follows it.
    assert_eq!(Theme::System.start_background(true), dark);
    assert_eq!(Theme::System.start_background(false), light);
}

#[test]
fn the_subtitle_tools_panel_is_closed_on_hi_until_opened_and_stays_so_after_a_restart() {
    let dir = TempDir::new("settings-subtitle-tools");
    let mut settings = Settings::load(open(&dir.0)).unwrap();
    let closed = SubtitleTools {
        open: false,
        tab: SubtitleToolsTab::Hi,
        manual_mode: ManualSyncMode::Shift,
    };
    assert_eq!(
        settings.subtitle_tools(),
        closed,
        "closed on HI until opened"
    );
    let on_sync = SubtitleTools {
        open: true,
        tab: SubtitleToolsTab::Sync,
        manual_mode: ManualSyncMode::Shift,
    };
    assert_eq!(settings.set_subtitle_tools(on_sync).unwrap(), on_sync);
    drop(settings);
    assert_eq!(
        Settings::load(open(&dir.0)).unwrap().subtitle_tools(),
        on_sync,
        "open on Sync after a restart"
    );
    assert_eq!(Settings::in_memory().subtitle_tools(), closed);

    // The mode of Manual sync (D105) is kept the same way.
    let mut settings = Settings::load(open(&dir.0)).unwrap();
    let visual = SubtitleTools {
        manual_mode: ManualSyncMode::Visual,
        ..on_sync
    };
    assert_eq!(settings.set_subtitle_tools(visual).unwrap(), visual);
    drop(settings);
    assert_eq!(
        Settings::load(open(&dir.0)).unwrap().subtitle_tools(),
        visual
    );
}

#[test]
fn a_panel_saved_open_on_manual_sync_starts_closed_and_keeps_its_mode() {
    // "Manual sync" moved from the tools panel to the editor of one subtitle (D108).
    let dir = TempDir::new("settings-subtitle-tools-manual");
    let db = open(&dir.0);
    db.write(|c| {
        c.execute(
            "INSERT INTO settings (key, value) VALUES ('subtitle_tools', ?1)",
            [r#"{"open":true,"tab":"manual","manualMode":"visual"}"#],
        )
    })
    .unwrap();
    assert_eq!(
        Settings::load(db).unwrap().subtitle_tools(),
        SubtitleTools {
            open: false,
            tab: SubtitleToolsTab::Hi,
            manual_mode: ManualSyncMode::Visual,
        }
    );
}

#[test]
fn mpv_opens_right_of_muxo_until_set_otherwise_and_stays_so_after_a_restart() {
    let dir = TempDir::new("settings-mpv-placement");
    let mut settings = Settings::load(open(&dir.0)).unwrap();
    assert_eq!(settings.mpv_placement(), MpvPlacement::RightOfMuxo);
    assert_eq!(
        settings.set_mpv_placement(MpvPlacement::System).unwrap(),
        MpvPlacement::System
    );
    drop(settings);
    assert_eq!(
        Settings::load(open(&dir.0)).unwrap().mpv_placement(),
        MpvPlacement::System
    );
}

#[test]
fn log_auto_refresh_is_off_until_switched_on_and_stays_so_after_a_restart() {
    let dir = TempDir::new("settings-log-auto-refresh");
    let mut settings = Settings::load(open(&dir.0)).unwrap();
    assert!(!settings.log_auto_refresh(), "off until switched on");
    assert!(settings.set_log_auto_refresh(true).unwrap());
    drop(settings);
    let mut settings = Settings::load(open(&dir.0)).unwrap();
    assert!(settings.log_auto_refresh(), "on after a restart");
    assert!(!settings.set_log_auto_refresh(false).unwrap());
    drop(settings);
    assert!(!Settings::load(open(&dir.0)).unwrap().log_auto_refresh());
    assert!(!Settings::in_memory().log_auto_refresh());
}

#[test]
fn mpv_stays_on_top_until_switched_off_and_stays_so_after_a_restart() {
    let dir = TempDir::new("settings-mpv-on-top");
    let mut settings = Settings::load(open(&dir.0)).unwrap();
    assert!(settings.mpv_on_top());
    assert!(!settings.set_mpv_on_top(false).unwrap());
    drop(settings);
    assert!(!Settings::load(open(&dir.0)).unwrap().mpv_on_top());
    assert!(Settings::in_memory().mpv_on_top());
}

#[test]
fn mpv_shows_in_the_editor_until_switched_off_and_stays_so_after_a_restart() {
    // D109: on by default, also in lists saved before the setting.
    let dir = TempDir::new("settings-mpv-in-editor");
    let mut settings = Settings::load(open(&dir.0)).unwrap();
    assert!(settings.mpv_in_editor());
    assert!(!settings.set_mpv_in_editor(false).unwrap());
    drop(settings);
    assert!(!Settings::load(open(&dir.0)).unwrap().mpv_in_editor());
    assert!(Settings::in_memory().mpv_in_editor());
}

#[test]
fn file_naming_starts_with_the_defaults_is_checked_and_survives_a_restart() {
    use muxo_core::output_name::{FileNaming, TitleSource, WithoutMatch};
    let dir = TempDir::new("settings-file-naming");
    let mut settings = Settings::load(open(&dir.0)).unwrap();
    let defaults = settings.file_naming().clone();
    assert_eq!(defaults, FileNaming::default());
    assert!(defaults.rename && defaults.leading_zero);
    assert_eq!(defaults.films, "{title} ({year})");
    assert_eq!(defaults.episodes, "{series} - S{season}E{episode}");
    assert_eq!(defaults.title_language, "de-DE");

    let naming = FileNaming {
        films: "  {original_title} [{year}] ".to_owned(),
        leading_zero: false,
        title_from: TitleSource::FileName,
        title_language: "original".to_owned(),
        without_match: WithoutMatch::Keep,
        ..defaults.clone()
    };
    let kept = settings.set_file_naming(&naming).unwrap();
    assert_eq!(kept.films, "{original_title} [{year}]", "trimmed");
    // Refused with what is wrong; the kept value stays.
    let wrong = FileNaming {
        films: "{series} ({year})".to_owned(),
        ..defaults.clone()
    };
    assert!(message(settings.set_file_naming(&wrong)).contains("{series}"));
    let unknown = FileNaming {
        title_language: "xx-XX".to_owned(),
        ..defaults.clone()
    };
    assert!(settings.set_file_naming(&unknown).is_err());
    assert_eq!(settings.file_naming(), &kept);

    drop(settings);
    let db = open(&dir.0);
    assert_eq!(
        Settings::load(Arc::clone(&db)).unwrap().file_naming(),
        &kept
    );

    // A stored value this Muxo cannot use counts as not set.
    db.write(|t| {
        t.execute(
            "UPDATE settings SET value = ?1 WHERE key = 'file_naming'",
            [r#"{"rename":true,"films":"{nope}","episodes":"{series}"}"#],
        )
    })
    .unwrap();
    assert_eq!(
        Settings::load(db).unwrap().file_naming(),
        &FileNaming::default()
    );
}

/// Settings that could not be read at start refuse every change with the reason (DS B9): before,
/// Muxo took the defaults in memory, and each change said it was saved and was lost on closing.
#[test]
fn unreadable_settings_refuse_changes_instead_of_losing_them() {
    let dir = TempDir::new("settings-unreadable");
    let db = open(&dir.0);
    db.write(|t| {
        t.execute("DROP TABLE settings", [])?;
        t.execute("CREATE TABLE settings (other TEXT)", [])
    })
    .unwrap();
    let error = Settings::load(Arc::clone(&db)).expect_err("a broken table cannot be read");

    let mut settings = Settings::unsaved(&error);
    let output = repo_root().join("out");
    let refused = settings.set_output_dir(&output.to_string_lossy());
    assert!(
        matches!(&refused, Err(AppError::InvalidState(m))
            if m.contains("not saved") && m.contains("Restart Muxo")),
        "{refused:?}"
    );
    assert_eq!(settings.output_dir(), None);
}

#[test]
fn the_file_list_width_is_kept_inside_its_limits() {
    use muxo_core::settings::FILE_LIST_WIDTHS;
    let dir = TempDir::new("file-list-width");
    let mut settings = Settings::load(open(&dir.0)).unwrap();
    assert_eq!(settings.file_list_width(), FILE_LIST_WIDTHS.default);
    assert_eq!(settings.set_file_list_width(400).unwrap(), 400);
    // Beyond the limits it is held at them (D206).
    assert_eq!(
        settings.set_file_list_width(9999).unwrap(),
        FILE_LIST_WIDTHS.max
    );
    assert_eq!(
        settings.set_file_list_width(10).unwrap(),
        FILE_LIST_WIDTHS.min
    );
    settings.set_file_list_width(360).unwrap();
    drop(settings);
    assert_eq!(Settings::load(open(&dir.0)).unwrap().file_list_width(), 360);
}

#[test]
fn the_finish_attention_is_on_until_switched_off() {
    let dir = TempDir::new("finish-attention");
    let mut settings = Settings::load(open(&dir.0)).unwrap();
    assert!(settings.finish_attention());
    assert!(!settings.set_finish_attention(false).unwrap());
    drop(settings);
    assert!(!Settings::load(open(&dir.0)).unwrap().finish_attention());
}
