//! Subtitle files outside the video (Inventar 7.1, 1.9, D34): what their names say (language,
//! forced, hearing impaired, commentary), which video they belong to, and how many cues they have.
//! The name rules are the old app's (`shared/subtitle-filename.ts`), with its test cases.

use std::path::{Path, PathBuf};

use serde::Serialize;
use specta::Type;

use crate::language;
use crate::series;

/// Subtitle formats Muxo adds: text subtitles mkvmerge reads, and VobSub by its `.idx` (D191),
/// which needs the `.sub` of the same name next to it (the pictures). A `.sub` alone is no
/// subtitle Muxo adds: it may be MicroDVD text, and a VobSub `.sub` comes with its `.idx`.
pub const SUBTITLE_EXTENSIONS: [&str; 5] = ["srt", "ass", "ssa", "vtt", "idx"];

/// The text subtitles among [`SUBTITLE_EXTENSIONS`]: one file each, as downloads give them.
pub const TEXT_SUBTITLE_EXTENSIONS: [&str; 4] = ["srt", "ass", "ssa", "vtt"];

/// Endings stripped before the tags are read; `.sub` too, so its name is read like the others.
const STRIPPED_EXTENSIONS: [&str; 6] = ["srt", "ass", "ssa", "sub", "vtt", "idx"];

const FLAG_TOKENS: [&str; 4] = ["forced", "sdh", "cc", "hi"];
const HI_REMOVED_TOKENS: [&str; 2] = ["nonhi", "nohi"];

/// What a subtitle file name says, e.g. "Film.en.sdh.srt".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameInfo {
    /// Lowercase code of 2 or 3 letters mkvmerge knows (D234), or "" when none was found.
    pub language: String,
    pub forced: bool,
    /// SDH, CC or HI (hearing impaired).
    pub hearing_impaired: bool,
    pub commentary: bool,
    /// The name without extension and without the tags read.
    pub base_name: String,
}

fn is_separator(c: char) -> bool {
    matches!(c, '.' | '_' | '-')
}

fn strip_extension(name: &str) -> &str {
    match name.rsplit_once('.') {
        Some((stem, ext))
            if STRIPPED_EXTENSIONS
                .iter()
                .any(|known| ext.eq_ignore_ascii_case(known)) =>
        {
            stem
        }
        _ => name,
    }
}

/// Reads the tags at the end of a subtitle file name (before the extension, separated by `.`,
/// `_` or `-`):
/// - the 2–3 letter language code nearest to the extension is the language ("Film.de.en.srt" → en);
///   other letters, as those of a release group ("x264-EVO"), belong to the name;
/// - "forced", "sdh", "cc" and "hi" before or after it are flags; "hi" is never Hindi ("hin");
/// - "nonHI", "noHI" and "no-hi" mean the HI parts were removed: not hearing impaired, and the
///   "no" of "no-hi" is not Norwegian;
/// - the first token is never a tag, so "en.srt" has no language;
/// - "commentary" or "comment" anywhere marks commentary.
pub fn read_name(file_name: &str) -> NameInfo {
    read_tags(file_name, None)
}

/// [`read_name`] for a subtitle of the video `video_name`: when it starts with the video's name, the
/// tags come after that, so "Get.It.srt" next to "Get.It.mkv" is not Italian (D235).
pub fn read_name_beside(file_name: &str, video_name: &str) -> NameInfo {
    read_tags(file_name, Some(&normalized(stem_of(video_name))))
}

/// `video`: the normalized name of the video the subtitle may belong to.
fn read_tags(file_name: &str, video: Option<&str>) -> NameInfo {
    let stem = strip_extension(file_name);
    // Tokens with where they start, so the base name keeps the original separators.
    let mut tokens: Vec<(&str, usize)> = Vec::new();
    let mut start = 0;
    for (i, c) in stem.char_indices() {
        if is_separator(c) {
            tokens.push((&stem[start..i], start));
            start = i + c.len_utf8();
        }
    }
    tokens.push((&stem[start..], start));

    // The first part is never a tag, nor is any of the video's name.
    let name_parts = video
        .filter(|video| !video.is_empty())
        .and_then(|video| {
            tokens
                .iter()
                .rposition(|(text, at)| normalized(&stem[..at + text.len()]) == video)
        })
        .map_or(1, |last| last + 1);

    let mut language: Option<String> = None;
    let mut forced = false;
    let mut hearing_impaired = false;
    let mut hi_removed = false;
    let mut cut = stem.len();
    let mut i = tokens.len();
    while i > name_parts {
        i -= 1;
        let (text, token_start) = tokens[i];
        let token = text.to_lowercase();
        if HI_REMOVED_TOKENS.contains(&token.as_str()) {
            hi_removed = true;
        } else if token == "hi"
            && i > name_parts
            && tokens[i - 1].0.eq_ignore_ascii_case("no")
            && stem[..token_start].ends_with('-')
        {
            // "no-hi" is one marker (HI removed), not Norwegian + hearing impaired.
            hi_removed = true;
            i -= 1;
            cut = tokens[i].1.saturating_sub(1);
            continue;
        } else if FLAG_TOKENS.contains(&token.as_str()) {
            if token == "forced" {
                forced = true;
            } else {
                hearing_impaired = true;
            }
        } else if language.is_none()
            && let Some(code) = language::code_in_name(&token)
        {
            language = Some(code);
        } else {
            break;
        }
        cut = token_start.saturating_sub(1);
    }

    let lower = file_name.to_lowercase();
    NameInfo {
        language: language.unwrap_or_default(),
        forced,
        hearing_impaired: hearing_impaired && !hi_removed,
        commentary: lower.contains("commentary") || lower.contains("comment"),
        base_name: stem[..cut.min(stem.len())].to_owned(),
    }
}

/// Lowercase letters and digits only, so "Film (2020)" and "film.2020" compare equal; of any
/// script, or two Japanese titles would be the same (D235).
fn normalized(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// A video's name without its extension.
fn stem_of(video_name: &str) -> &str {
    video_name
        .rsplit_once('.')
        .map_or(video_name, |(stem, _)| stem)
}

/// True if a file is a subtitle Muxo adds (by its extension, any case).
pub fn is_subtitle(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
        SUBTITLE_EXTENSIONS
            .iter()
            .any(|k| e.eq_ignore_ascii_case(k))
    })
}

/// True if a file is a text subtitle Muxo adds (by its extension, any case).
pub fn is_text_subtitle(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
        TEXT_SUBTITLE_EXTENSIONS
            .iter()
            .any(|k| e.eq_ignore_ascii_case(k))
    })
}

/// True if a file is the index of a VobSub subtitle (`.idx`, any case, D191).
pub fn is_vobsub(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("idx"))
}

/// The name of the pictures of a VobSub index: `Film.de.idx` → `Film.de.sub`, with the ending in
/// the case of the index's (`.IDX` → `.SUB`).
pub fn vobsub_pictures_name(idx: &Path) -> PathBuf {
    let upper = idx
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e == "IDX");
    idx.with_extension(if upper { "SUB" } else { "sub" })
}

/// The `.sub` next to a VobSub index on disk, in either case; `None` when there is none.
pub fn vobsub_pictures(idx: &Path) -> Option<PathBuf> {
    [idx.with_extension("sub"), idx.with_extension("SUB")]
        .into_iter()
        .find(|p| p.is_file())
}

/// True when Muxo's copy of an added subtitle is all there: the file, and for VobSub its `.sub`.
pub fn copy_complete(copy: &Path) -> bool {
    copy.is_file() && (!is_vobsub(copy) || vobsub_pictures_name(copy).is_file())
}

/// How deep [`subtitle_files`] looks below a folder.
const MAX_DEPTH: usize = 8;

/// The subtitle files among some paths: what [`subtitle_files`] found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FoundSubtitles {
    pub files: Vec<PathBuf>,
    /// Given files that are no subtitles.
    pub skipped: usize,
}

/// The subtitle files among `paths` for the Subtitles tab (D74): a subtitle as it is (also one
/// inside an archive, D59), the subtitles of a folder and its subfolders (links not followed, at
/// most [`MAX_DEPTH`] deep), each folder sorted by name. Folders that cannot be read are left
/// out with a log line.
pub fn subtitle_files(paths: &[PathBuf]) -> FoundSubtitles {
    let mut found = FoundSubtitles::default();
    for path in paths {
        if path.is_dir() {
            collect_subtitles(path, 0, &mut found.files);
        } else if is_subtitle(path) {
            found.files.push(path.clone());
        } else {
            found.skipped += 1;
        }
    }
    found
}

fn collect_subtitles(folder: &Path, depth: usize, files: &mut Vec<PathBuf>) {
    let entries = match std::fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(e) => {
            log::warn!("Reading {} for subtitles failed: {e}", folder.display());
            return;
        }
    };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|entry| entry.file_name().to_ascii_lowercase());
    for entry in entries {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        let path = entry.path();
        if kind.is_dir() {
            if depth < MAX_DEPTH {
                collect_subtitles(&path, depth + 1, files);
            }
        } else if kind.is_file() && is_subtitle(&path) {
            files.push(path);
        }
    }
}

/// True when a subtitle file belongs to a video in the same folder: its name without the tags
/// equals the video name without extension ("Film.de.forced.srt" ↔ "Film.mkv").
pub fn belongs_to(subtitle_name: &str, video_name: &str) -> bool {
    if !is_subtitle(Path::new(subtitle_name)) {
        return false;
    }
    let video = normalized(stem_of(video_name));
    !video.is_empty() && normalized(&read_name_beside(subtitle_name, video_name).base_name) == video
}

/// Shortest name that counts for a sure match by name ("heat" alone is too weak).
const MIN_SURE_KEY: usize = 6;

/// What a file name says for matching: its season and episode, and its name in letters and digits.
struct MatchKey {
    episode: Option<(u32, u32)>,
    name: String,
}

fn episode_of(file_name: &str) -> Option<(u32, u32)> {
    let info = series::detect(Path::new(file_name))?;
    Some((info.season, info.episode?))
}

/// A trailing "subs", "sub", "subtitle(s)" (with "_" before it) says nothing about the video.
fn without_subs_word(base: &str) -> &str {
    for word in ["subtitles", "subtitle", "subs", "sub"] {
        let Some(start) = base.len().checked_sub(word.len()) else {
            continue;
        };
        if base
            .get(start..)
            .is_some_and(|end| end.eq_ignore_ascii_case(word))
        {
            let rest = &base[..start];
            return rest.strip_suffix('_').unwrap_or(rest);
        }
    }
    base
}

/// For each subtitle file name, the index of the one video in `videos` (file names) it surely
/// belongs to, else `None` (D44). Taken over from the old app (`findConfidentVideoForSubtitle`):
/// - a subtitle with season and episode fits the one video with the same ones;
/// - else its name without tags fits the one video of the same name, or the one whose name
///   starts the other ("The Intern (2015).mkv" ↔ "The.Intern.2015.720p.BluRay.de.srt"),
///   both at least 6 letters and digits long.
///
/// Several candidates mean none: a suggestion must not guess. Unlike [`belongs_to`] the folders
/// may differ, as in a folder of downloaded subtitles.
pub fn sure_videos(
    subtitles: &[impl AsRef<str>],
    videos: &[impl AsRef<str>],
) -> Vec<Option<usize>> {
    let keys: Vec<MatchKey> = videos
        .iter()
        .map(|video| {
            let video = video.as_ref();
            MatchKey {
                episode: episode_of(video),
                name: normalized(stem_of(video)),
            }
        })
        .collect();
    subtitles
        .iter()
        .map(|subtitle| sure_video(subtitle.as_ref(), &keys))
        .collect()
}

/// For each subtitle, the index in `episodes` (paths of episode files) of the episode its name
/// names by season and episode (D60): "Show.S02E03.de.srt" goes to the file of season 2, episode
/// 3, or to a double episode that covers it ("S02E02-E03"). `None` without a number in the name or
/// without exactly one such episode; the user then picks one.
pub fn episode_matches(
    subtitles: &[impl AsRef<str>],
    episodes: &[impl AsRef<str>],
) -> Vec<Option<usize>> {
    let infos: Vec<Option<series::SeriesInfo>> = episodes
        .iter()
        .map(|episode| series::detect(Path::new(episode.as_ref())))
        .collect();
    subtitles
        .iter()
        .map(|subtitle| {
            let info = series::detect(Path::new(subtitle.as_ref()))?;
            let wanted = info.episode?;
            let mut hits = infos.iter().enumerate().filter(|(_, episode)| {
                episode.as_ref().is_some_and(|e| {
                    e.season == info.season
                        && e.episode.is_some_and(|first| {
                            first <= wanted && wanted <= e.last_episode.unwrap_or(first)
                        })
                })
            });
            match (hits.next(), hits.next()) {
                (Some((index, _)), None) => Some(index),
                _ => None,
            }
        })
        .collect()
}

/// One subtitle of the season dialog (D60, D86): the episode its name names (index into the
/// episodes), and where that code is in its name, for marking it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct EpisodeMatch {
    pub episode: Option<u32>,
    pub code: Option<series::CodeSpan>,
}

/// [`episode_matches`] with the code of each subtitle's name.
pub fn episode_matches_with_codes(
    subtitles: &[impl AsRef<str>],
    episodes: &[impl AsRef<str>],
) -> Vec<EpisodeMatch> {
    episode_matches(subtitles, episodes)
        .into_iter()
        .zip(subtitles)
        .map(|(index, subtitle)| EpisodeMatch {
            episode: index.and_then(|i| u32::try_from(i).ok()),
            code: series::episode_code_span(subtitle.as_ref()),
        })
        .collect()
}

fn sure_video(subtitle: &str, videos: &[MatchKey]) -> Option<usize> {
    if let Some(episode) = episode_of(subtitle) {
        return single(videos, |key| key.episode == Some(episode));
    }
    let name = normalized(without_subs_word(&read_name(subtitle).base_name));
    let long_enough = |name: &str| name.chars().count() >= MIN_SURE_KEY;
    if !long_enough(&name) {
        return None;
    }
    // A video of exactly this name wins over longer variants ("… Extended").
    if videos.iter().any(|key| key.name == name) {
        return single(videos, |key| key.name == name);
    }
    single(videos, |key| {
        long_enough(&key.name) && (name.starts_with(&key.name) || key.name.starts_with(&name))
    })
}

/// The index of the one video that fits; `None` for none or several.
fn single(videos: &[MatchKey], fits: impl Fn(&MatchKey) -> bool) -> Option<usize> {
    let mut hits = videos.iter().enumerate().filter(|(_, key)| fits(key));
    match (hits.next(), hits.next()) {
        (Some((index, _)), None) => Some(index),
        _ => None,
    }
}

/// The character set of a text subtitle for mkvmerge (D34): `UTF-8` when the bytes are UTF-8
/// (with or without byte order mark), `None` for a UTF-16 byte order mark (mkvmerge reads that
/// itself), else `windows-1252`, the usual one of older Western subtitles. mkvmerge would
/// otherwise read such a file in the system's character set and lose the umlauts.
pub fn charset_of(content: &[u8]) -> Option<&'static str> {
    if content.starts_with(&[0xFF, 0xFE]) || content.starts_with(&[0xFE, 0xFF]) {
        return None;
    }
    Some(if std::str::from_utf8(content).is_ok() {
        "UTF-8"
    } else {
        "windows-1252"
    })
}

/// The number of cues in a subtitle: lines with "-->" (SRT, VTT), starting with "Dialogue:"
/// (ASS, SSA) or, in a VobSub index, with "timestamp:" (one per picture, D191). Bytes that are no
/// UTF-8 do not matter for this.
pub fn count_cues(content: &[u8], extension: &str) -> u32 {
    let text = String::from_utf8_lossy(content);
    let ass = extension.eq_ignore_ascii_case("ass") || extension.eq_ignore_ascii_case("ssa");
    let idx = extension.eq_ignore_ascii_case("idx");
    let count = text
        .lines()
        .filter(|line| {
            if ass {
                line.trim_start().starts_with("Dialogue:")
            } else if idx {
                line.trim_start().starts_with("timestamp:")
            } else {
                line.contains("-->")
            }
        })
        .count();
    u32::try_from(count).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subtitles_go_to_the_episode_their_name_names() {
        let episodes = [
            "D:/Show/Season 02/Show.S02E01.1080p.mkv",
            "D:/Show/Season 02/Show.S02E02-E03.1080p.mkv",
            "D:/Show/Season 02/Show.S02E04.1080p.mkv",
        ];
        let subtitles = [
            "Show.S02E01.WEB.de.srt",
            "show.s02e03.en.sdh.srt",
            "Show.2x04.srt",
            "Show.S01E01.de.srt",
            "Show - German.srt",
        ];
        assert_eq!(
            episode_matches(&subtitles, &episodes),
            [Some(0), Some(1), Some(2), None, None]
        );
        // Two files of the same episode: no guess.
        let twice = ["D:/a/Show.S01E01.mkv", "D:/b/Show.S01E01.mkv"];
        assert_eq!(episode_matches(&["Show.S01E01.srt"], &twice), [None]);

        // With the code of each name for the dialog to mark (D86).
        let with_codes = episode_matches_with_codes(&subtitles, &episodes);
        assert_eq!(with_codes[0].episode, Some(0));
        assert_eq!(
            with_codes[0].code,
            Some(series::CodeSpan { start: 5, end: 11 })
        );
        assert_eq!(with_codes[4].code, None);
    }

    /// The old app's cases (`tests/subtitle-filename.test.ts`): name, language, forced, HI, base.
    const CASES: &[(&str, &str, bool, bool, &str)] = &[
        ("Film.srt", "", false, false, "Film"),
        ("Film.en.srt", "en", false, false, "Film"),
        ("Film_en.srt", "en", false, false, "Film"),
        ("Film-de.ass", "de", false, false, "Film"),
        ("Film.ger.srt", "ger", false, false, "Film"),
        ("Film.EN.SRT", "en", false, false, "Film"),
        ("Film.en.forced.srt", "en", true, false, "Film"),
        ("Film.forced.en.srt", "en", true, false, "Film"),
        ("Film_en_forced.srt", "en", true, false, "Film"),
        ("Film-forced-de.srt", "de", true, false, "Film"),
        ("Film.en.sdh.srt", "en", false, true, "Film"),
        ("Film.sdh.en.srt", "en", false, true, "Film"),
        ("Film_en_sdh.srt", "en", false, true, "Film"),
        ("Film.en.cc.srt", "en", false, true, "Film"),
        ("Film.en.forced.sdh.srt", "en", true, true, "Film"),
        ("Film.hi.srt", "", false, true, "Film"),
        ("Film.en.hi.srt", "en", false, true, "Film"),
        ("Film.hi.en.srt", "en", false, true, "Film"),
        ("Film.hin.srt", "hin", false, false, "Film"),
        (
            "The.Intern.2015.720p.BluRay.x264-SPARKS-HI.srt",
            "",
            false,
            true,
            "The.Intern.2015.720p.BluRay.x264-SPARKS",
        ),
        ("Film.ID3.eng.no-hi.srt", "eng", false, false, "Film.ID3"),
        ("Film.no-hi.srt", "", false, false, "Film"),
        ("Film.en-noHI.srt", "en", false, false, "Film"),
        ("Film.no.hi.srt", "no", false, true, "Film"),
        ("Film.de.en.srt", "en", false, false, "Film.de"),
        (
            "The.Movie.2020.en.srt",
            "en",
            false,
            false,
            "The.Movie.2020",
        ),
        ("The.Movie.2020.srt", "", false, false, "The.Movie.2020"),
        ("Show.S01E02.de.srt", "de", false, false, "Show.S01E02"),
        ("Film.en.sdh-nonHI.srt", "en", false, false, "Film"),
        ("Film.en-nonHI.srt", "en", false, false, "Film"),
        // A code no language has, and the letters of a release group (D234).
        ("Film.jp.srt", "ja", false, false, "Film"),
        (
            "Film.2020.x264-EVO.srt",
            "",
            false,
            false,
            "Film.2020.x264-EVO",
        ),
        ("Film.WEB-DL.srt", "", false, false, "Film.WEB-DL"),
        ("X.Men.srt", "", false, false, "X.Men"),
        ("en.srt", "", false, false, "en"),
        ("forced.srt", "", false, false, "forced"),
    ];

    #[test]
    fn names_are_read_as_in_the_old_app() {
        for &(name, language, forced, hi, base) in CASES {
            let info = read_name(name);
            assert_eq!(info.language, language, "{name}: language");
            assert_eq!(info.forced, forced, "{name}: forced");
            assert_eq!(info.hearing_impaired, hi, "{name}: hearing impaired");
            assert_eq!(info.base_name, base, "{name}: base name");
        }
    }

    #[test]
    fn commentary_anywhere_in_the_name() {
        assert!(read_name("Film.Commentary.en.srt").commentary);
        assert!(!read_name("Film.en.srt").commentary);
    }

    #[test]
    fn subtitles_belong_to_the_video_of_the_same_name() {
        let cases = [
            ("Film.srt", "Film.mkv", true),
            ("Film.de.srt", "Film.mkv", true),
            ("Film.en.forced.ass", "Film.mkv", true),
            ("film.EN.hi.vtt", "Film.mkv", true),
            ("Film (2020).de.srt", "Film (2020).mkv", true),
            // D235: the video's own ending is no tag, and every script counts.
            ("Film-EVO.srt", "Film-EVO.mkv", true),
            ("Film-EVO.de.srt", "Film-EVO.mkv", true),
            ("Get.It.srt", "Get.It.mkv", true),
            ("Get.It.srt", "Get.mkv", true),
            ("君の名は.2016.ja.srt", "君の名は (2016).mkv", true),
            ("天気の子.2016.ja.srt", "君の名は (2016).mkv", false),
            ("Амели.ru.srt", "Амели.mkv", true),
            ("Film.de.sub", "Film.mkv", false),
            ("Film 2.de.srt", "Film.mkv", false),
            ("Other.de.srt", "Film.mkv", false),
            ("Film.de.txt", "Film.mkv", false),
        ];
        for (subtitle, video, expected) in cases {
            assert_eq!(
                belongs_to(subtitle, video),
                expected,
                "{subtitle} / {video}"
            );
        }
    }

    #[test]
    fn the_tags_come_after_the_name_of_the_video() {
        let beside = |subtitle: &str, video: &str| {
            let info = read_name_beside(subtitle, video);
            (info.language, info.base_name)
        };
        let (none, it) = (String::new(), "it".to_owned());
        assert_eq!(
            beside("Get.It.srt", "Get.It.mkv"),
            (none.clone(), "Get.It".into())
        );
        assert_eq!(beside("Get.It.srt", "Get.mkv"), (it.clone(), "Get".into()));
        assert_eq!(beside("Get.It.it.srt", "Get.It.mkv"), (it, "Get.It".into()));
        assert_eq!(
            beside("Other.de.srt", "Get.It.mkv"),
            ("de".into(), "Other".into())
        );
        assert!(read_name_beside("Get.It.no-hi.srt", "Get.It.mkv").language == none);
    }

    /// The old app's cases (`tests/subtitle-video-match-confident.test.ts`).
    #[test]
    fn a_subtitle_surely_fits_one_video_or_none() {
        let sure = |subtitle: &str, videos: &[&str]| sure_videos(&[subtitle], videos)[0];
        // Never just because it is the only video.
        let sub = "The.Intern.2015.720p.BluRay.x264-SPARKS.de.srt";
        assert_eq!(sure(sub, &["Collateral (2004).mkv"]), None);
        // A release name fits the clean name, and the other way round.
        let movies = ["The Intern (2015).mkv", "Heat (1995).mkv"];
        assert_eq!(
            sure(
                "The.Intern.2015.720p.BluRay.x264-SPARKS.de.forced.srt",
                &movies
            ),
            Some(0)
        );
        let movies = ["Heat.1995.2160p.UHD.BluRay.mkv", "Ronin (1998).mkv"];
        assert_eq!(sure("Ronin (1998).de.srt", &movies), Some(1));
        assert_eq!(sure("Heat.1995.de.srt", &movies), Some(0));
        // The exact name wins over a longer variant.
        let movies = ["The Intern (2015).mkv", "The Intern (2015) Extended.mkv"];
        assert_eq!(sure("The.Intern.2015.de.srt", &movies), Some(0));
        // Several fit, or the name is too short: none.
        assert_eq!(
            sure("Heat.1995.de.srt", &["Heat (1995).mkv", "Heat 1995.mkv"]),
            None
        );
        let movies = ["Ronin (1998) Part.mkv", "Ronin (1998) Cut.mkv"];
        assert_eq!(sure("Ronin.1998.de.srt", &movies), None);
        assert_eq!(sure("Up.de.srt", &["Up (2009).mkv"]), None);
        // Titles of another script are compared by their letters, not only by the year (D235).
        let movies = ["もののけ姫.1997.1080p.mkv", "千と千尋の神隠し (2001).mkv"];
        assert_eq!(sure("千と千尋の神隠し.2001.ja.srt", &movies), Some(1));
        assert_eq!(sure("耳をすませば.1997.1080p.ja.srt", &movies), None);
        // Series: season and episode, exactly one hit.
        let episodes = ["Dark.S01E02.mkv", "Dark.S01E03.mkv", "Other.S02E03.mkv"];
        assert_eq!(sure("Dark.S01E03.de.srt", &episodes), Some(1));
        assert_eq!(sure("Dark.S01E09.de.srt", &episodes), None);
        assert_eq!(sure("x.srt", &[] as &[&str]), None);
        // A trailing "subs" word does not count.
        assert_eq!(
            sure("Collateral.2004_subs.de.srt", &["Collateral (2004).mkv"]),
            Some(0)
        );
    }

    #[test]
    fn the_charset_is_utf8_or_windows_1252() {
        assert_eq!(charset_of("Grüße".as_bytes()), Some("UTF-8"));
        assert_eq!(charset_of(b"\xef\xbb\xbfHallo"), Some("UTF-8"));
        assert_eq!(charset_of(b"Gr\xfc\xdfe"), Some("windows-1252"));
        assert_eq!(charset_of(b"\xff\xfeH\x00"), None);
    }

    #[test]
    fn cues_are_counted_per_format() {
        let srt = b"1\r\n00:00:01,000 --> 00:00:02,000\r\nHall\xf6\r\n\r\n2\r\n00:00:03,000 --> 00:00:04,000\r\nJa\r\n";
        assert_eq!(count_cues(srt, "srt"), 2);
        let ass = "[Events]\nFormat: Layer, Start, End, Text\nDialogue: 0,0:00:01.00,0:00:02.00,Hi\nComment: 0,x\nDialogue: 0,0:00:03.00,0:00:04.00,Ja\n";
        assert_eq!(count_cues(ass.as_bytes(), "ASS"), 2);
        assert_eq!(
            count_cues(b"WEBVTT\n\n00:01.000 --> 00:02.000\nA\n", "vtt"),
            1
        );
        let idx = "# VobSub index file, v7 (do not modify this line!)\nsize: 720x480\nid: de, index: 0\ntimestamp: 00:00:01:000, filepos: 000000000\ntimestamp: 00:00:03:000, filepos: 000000800\n";
        assert_eq!(count_cues(idx.as_bytes(), "IDX"), 2);
    }

    /// D191: VobSub is added by its `.idx`; a `.sub` alone is none (it may be MicroDVD text).
    #[test]
    fn vobsub_counts_by_its_index() {
        assert!(is_subtitle(Path::new("Film.de.idx")));
        assert!(is_subtitle(Path::new("FILM.DE.IDX")));
        assert!(!is_subtitle(Path::new("Film.de.sub")));
        assert!(is_vobsub(Path::new("Film.de.IDX")));
        assert!(!is_text_subtitle(Path::new("Film.de.idx")));
        assert!(is_text_subtitle(Path::new("Film.de.srt")));
        assert!(belongs_to("Film (2020).de.forced.idx", "Film (2020).mkv"));
        assert!(!belongs_to("Film (2020).de.sub", "Film (2020).mkv"));
        let info = read_name("Film.en.sdh.idx");
        assert_eq!(info.language, "en");
        assert!(info.hearing_impaired);
        assert_eq!(info.base_name, "Film");
        assert_eq!(
            vobsub_pictures_name(Path::new("a/Film.de (2).idx")),
            Path::new("a/Film.de (2).sub")
        );
        assert_eq!(
            vobsub_pictures_name(Path::new("a/FILM.IDX")),
            Path::new("a/FILM.SUB")
        );
    }
}
