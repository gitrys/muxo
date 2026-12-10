//! The rules for track proposals (D12, D22): language profiles chosen by the original language,
//! keywords for the kind of a subtitle, and the forced-by-cues rule.
//!
//! The defaults below are the user's configuration of the old app (three columns English / German
//! / other, now three profiles); the rule editor changes them, the library stores them (D26).

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::AppError;
use crate::language::{LanguageMapping, LanguageTag};
use crate::mkvmerge::TrackKind;

/// What a profile slot names as language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum LanguageRef {
    Code(LanguageTag),
    /// The original language of the file; matches nothing while it is unknown.
    Original,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum SubtitleKind {
    Forced,
    Full,
    Sdh,
    Commentary,
}

impl SubtitleKind {
    pub fn label(self) -> &'static str {
        match self {
            SubtitleKind::Forced => "Forced",
            SubtitleKind::Full => "Full",
            SubtitleKind::Sdh => "SDH",
            SubtitleKind::Commentary => "Commentary",
        }
    }
}

/// The language a slot condition names (D137).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ConditionLanguage {
    /// The slot's own language, so the condition follows when the slot's language changes (as
    /// "Only without Full" did, D129).
    Slot,
    /// The original language of the file; the condition is skipped while it is unknown.
    Original,
    Code(LanguageTag),
}

impl ConditionLanguage {
    /// The language as a slot would name it, `slot` being the language of the condition's slot.
    pub fn resolve(&self, slot: &LanguageRef) -> LanguageRef {
        match self {
            ConditionLanguage::Slot => slot.clone(),
            ConditionLanguage::Original => LanguageRef::Original,
            ConditionLanguage::Code(tag) => LanguageRef::Code(tag.clone()),
        }
    }
}

/// Which kept subtitles fulfil a subtitle condition (D137).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ConditionKind {
    /// Full or SDH: both carry the dialogue.
    FullOrSdh,
    Full,
    Sdh,
    Forced,
    Commentary,
}

impl ConditionKind {
    pub fn matches(self, kind: SubtitleKind) -> bool {
        match self {
            ConditionKind::FullOrSdh => matches!(kind, SubtitleKind::Full | SubtitleKind::Sdh),
            ConditionKind::Full => kind == SubtitleKind::Full,
            ConditionKind::Sdh => kind == SubtitleKind::Sdh,
            ConditionKind::Forced => kind == SubtitleKind::Forced,
            ConditionKind::Commentary => kind == SubtitleKind::Commentary,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ConditionKind::FullOrSdh => "Full or SDH",
            ConditionKind::Full => "Full",
            ConditionKind::Sdh => "SDH",
            ConditionKind::Forced => "Forced",
            ConditionKind::Commentary => "Commentary",
        }
    }
}

/// An audio slot keeps its tracks only while the file keeps no audio track (commentary aside) in
/// this language (D137).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AudioCondition {
    pub language: ConditionLanguage,
}

/// A subtitle slot keeps its tracks only while the file keeps no subtitle of this kind in this
/// language (D137).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SubtitleCondition {
    pub language: ConditionLanguage,
    pub kind: ConditionKind,
}

/// The default of a slot's `enabled`: on, as for rules stored before D139.
fn on() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AudioSlot {
    pub language: LanguageRef,
    /// The first kept audio track on this slot becomes the default track. At most one audio slot
    /// of a profile is the default slot (`RuleSet::checked` keeps the first).
    pub default: bool,
    /// All must hold for the slot to keep its tracks (D137); none: always.
    #[serde(default)]
    pub conditions: Vec<AudioCondition>,
    /// Off: the slot takes no tracks; they count as tracks no slot takes, and it is never the
    /// default slot (D139, D183).
    #[serde(default = "on")]
    pub enabled: bool,
    /// Of the slot's main audio tracks, a worse copy of the same sound goes (D181): same title
    /// apart from codec and channels, at most as many channels, a worse or equal format. Off in
    /// rules stored before.
    #[serde(default)]
    pub best_only: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SubtitleSlot {
    pub language: LanguageRef,
    pub kind: SubtitleKind,
    /// The first kept subtitle track on this slot becomes the default track. At most one
    /// subtitle slot of a profile is the default slot (`RuleSet::checked` keeps the first).
    pub default: bool,
    /// All must hold for the slot to keep its tracks (D137); none: always. "Only without Full"
    /// (D129) is the condition "no Full in the slot's language".
    #[serde(default)]
    pub conditions: Vec<SubtitleCondition>,
    /// Off: the slot takes no tracks; they count as tracks no slot takes, and it is never the
    /// default slot (D139, D183).
    #[serde(default = "on")]
    pub enabled: bool,
}

/// Which tracks to keep, in which order, for files of certain original languages.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub name: String,
    /// Which default profile this is (`english`, `german`, `other`), so it can be reset to its
    /// default alone, also after a rename; `None` for profiles the user added.
    #[serde(default)]
    pub preset: Option<String>,
    /// Original languages the profile applies to; empty means "all others" (the fallback, also
    /// used while the original language is unknown).
    pub original_languages: Vec<LanguageTag>,
    /// In the order the tracks are proposed.
    pub audio: Vec<AudioSlot>,
    pub subtitles: Vec<SubtitleSlot>,
}

/// Words in a track title that hint at its kind; matched as whole words, ignoring case.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Keywords {
    pub forced: Vec<String>,
    pub sdh: Vec<String>,
    pub commentary: Vec<String>,
}

/// A subtitle with far fewer entries than the longest one it is compared with is likely forced.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ForcedByCues {
    /// Whether the rule applies (D140). Rules stored before the switch existed have it on; before,
    /// 0 % turned the rule off (`migrate_stored` turns that into this).
    #[serde(default = "on")]
    pub enabled: bool,
    /// At most this share of the longest subtitle's entries, in percent.
    pub max_percent: u32,
    /// The longest subtitle needs at least this many entries, so short clips prove nothing.
    pub min_reference: u32,
}

/// What happens to audio and subtitle tracks no slot of the profile takes (D138). Before, a switch
/// `removeUnlisted` chose between `Remove` and `Keep`, and D138 to D183 there was `disable`
/// (`migrate_stored` turns both into this).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum Unlisted {
    /// They stay, after the tracks the slots take.
    Keep,
    /// They leave the file.
    Remove,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
// Missing fields take the defaults, so rules stored before a field existed still load.
#[serde(rename_all = "camelCase", default)]
pub struct RuleSet {
    /// The first profile whose languages include the original language applies; otherwise the
    /// first one without languages.
    pub profiles: Vec<Profile>,
    /// What happens to audio and subtitle tracks that match no slot of the profile (D138).
    pub unlisted: Unlisted,
    pub keywords: Keywords,
    pub forced_by_cues: ForcedByCues,
    pub naming: Naming,
    /// Languages for audio and subtitle tracks without one, from words in the title (D25); the
    /// first rule whose keyword the title holds (as a whole word) applies. Empty: off.
    pub language_corrections: Vec<LanguageCorrection>,
    /// Codes that count as another language (D158): a track whose file gives one gets the other,
    /// for the rules, the names and the remux; so does the original language. The first that
    /// covers a language applies. Empty: off.
    pub language_mappings: Vec<LanguageMapping>,
    pub subtitle_duplicates: SubtitleDuplicates,
    /// The audio formats for "Best only" (D181, D184), best first, as `Track::format` names them
    /// ("E-AC-3 Atmos"). Of two copies of the same sound the one in the higher format stays; a
    /// format not listed is never removed and removes nothing.
    pub audio_formats: Vec<String>,
}

impl RuleSet {
    /// An audio format's place in [`RuleSet::audio_formats`] (0 is best, case is ignored); `None`
    /// when it is not listed.
    pub fn audio_rank(&self, format: &str) -> Option<usize> {
        self.audio_formats
            .iter()
            .position(|f| f.eq_ignore_ascii_case(format))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LanguageCorrection {
    pub keywords: Vec<String>,
    pub language: LanguageTag,
}

/// Subtitles the rules remove besides those no slot takes (D25).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SubtitleDuplicates {
    /// Words in a title that remove a subtitle ("Remove by title"), e.g. ones made for a dub.
    pub dub_keywords: Vec<String>,
    /// The subtitle formats (D45, gitrys/muxo#26), best first: mkvmerge's codec name → the format
    /// the track table shows. Of kept subtitles with the same name and language only the one in
    /// the best format stays; several codecs may share a format, the topmost row counts. Codecs
    /// not listed keep mkvmerge's name and rank after all listed ones (the first in file order
    /// wins among them).
    pub formats: Vec<(String, String)>,
}

impl SubtitleDuplicates {
    /// The format of a subtitle codec, else mkvmerge's name.
    pub fn format_name(&self, codec: &str) -> String {
        self.formats
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(codec))
            .map_or_else(|| codec.to_owned(), |(_, format)| format.clone())
    }

    /// The codec's place in the order (0 is best): the topmost row with its format; `None` when
    /// the codec is not listed.
    pub fn rank(&self, codec: &str) -> Option<usize> {
        let (_, format) = self
            .formats
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(codec))?;
        self.formats
            .iter()
            .position(|(_, f)| f.eq_ignore_ascii_case(format))
    }
}

/// Turns stored rules into the current form (D45, D92, D137, D140, D183). Rules already in the
/// current form stay as they are.
pub fn migrate_stored(rules: &mut serde_json::Value) {
    migrate_format_priority(rules);
    migrate_codec_names(rules);
    migrate_only_without_full(rules);
    migrate_remove_unlisted(rules);
    migrate_disable(rules);
    migrate_cues_off(rules);
    migrate_language_mappings(rules);
}

/// Muxo no longer switches tracks off by rule (D183): `unlisted: "disable"` becomes `"remove"`,
/// and the slots' `whenMet` goes, so a met condition removes, as before D139. A slot switched off
/// keeps its `enabled`; it now takes no tracks.
fn migrate_disable(rules: &mut serde_json::Value) {
    let Some(rules) = rules.as_object_mut() else {
        return;
    };
    if rules.get("unlisted").and_then(serde_json::Value::as_str) == Some("disable") {
        rules.insert("unlisted".to_owned(), serde_json::Value::from("remove"));
    }
    let Some(profiles) = rules
        .get_mut("profiles")
        .and_then(serde_json::Value::as_array_mut)
    else {
        return;
    };
    for profile in profiles {
        for kind in ["audio", "subtitles"] {
            let Some(slots) = profile
                .get_mut(kind)
                .and_then(serde_json::Value::as_array_mut)
            else {
                continue;
            };
            for slot in slots {
                if let Some(slot) = slot.as_object_mut() {
                    slot.remove("whenMet");
                }
            }
        }
    }
}

/// Turns the rows of "Same language" with one code each (`{from, to}`, first form of D158) into
/// one row per language with its codes, in the order the languages first came.
fn migrate_language_mappings(rules: &mut serde_json::Value) {
    let Some(list) = rules
        .get_mut("languageMappings")
        .and_then(serde_json::Value::as_array_mut)
    else {
        return;
    };
    if !list.iter().any(|m| m.get("from").is_some()) {
        return;
    }
    let mut grouped: Vec<serde_json::Value> = Vec::with_capacity(list.len());
    for mapping in list.drain(..) {
        let text = |key: &str| {
            mapping
                .get(key)
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
        };
        let (Some(from), Some(to)) = (text("from"), text("to")) else {
            grouped.push(mapping);
            continue;
        };
        let row = grouped
            .iter_mut()
            .find(|g| g.get("language").and_then(serde_json::Value::as_str) == Some(to.as_str()))
            .and_then(|g| g.get_mut("codes"))
            .and_then(serde_json::Value::as_array_mut);
        match row {
            Some(codes) => codes.push(serde_json::Value::from(from)),
            None => grouped.push(serde_json::json!({ "language": to, "codes": [from] })),
        }
    }
    *list = grouped;
}

/// Turns "0 %", which switched the cue rule off before it had a switch, into the switch off with
/// the default share (D140), so switching it on again gives a share that does something.
fn migrate_cues_off(rules: &mut serde_json::Value) {
    let Some(cues) = rules
        .get_mut("forcedByCues")
        .and_then(serde_json::Value::as_object_mut)
    else {
        return;
    };
    if cues.get("maxPercent").and_then(serde_json::Value::as_u64) != Some(0) {
        return;
    }
    cues.insert("enabled".to_owned(), serde_json::Value::Bool(false));
    cues.insert(
        "maxPercent".to_owned(),
        serde_json::Value::from(RuleSet::default().forced_by_cues.max_percent),
    );
}

/// Turns the switch `removeUnlisted` into `unlisted` (D138): on was `remove`, off was `keep`. A
/// stored `unlisted` wins; the switch goes either way. Without either the default applies.
fn migrate_remove_unlisted(rules: &mut serde_json::Value) {
    let Some(rules) = rules.as_object_mut() else {
        return;
    };
    let Some(old) = rules.remove("removeUnlisted") else {
        return;
    };
    let Some(remove) = old.as_bool() else {
        return;
    };
    rules
        .entry("unlisted")
        .or_insert_with(|| serde_json::Value::from(if remove { "remove" } else { "keep" }));
}

/// Turns "Only without Full" (D129, `onlyWithoutFull`) into the slot condition "no Full in the
/// slot's language" (D137). It only ever applied to SDH slots; on others the old check cleared it,
/// so it goes without a condition there. A slot that already has the condition does not get it
/// twice.
fn migrate_only_without_full(rules: &mut serde_json::Value) {
    let Some(profiles) = rules
        .get_mut("profiles")
        .and_then(serde_json::Value::as_array_mut)
    else {
        return;
    };
    let condition = serde_json::json!({ "language": "slot", "kind": "full" });
    for profile in profiles {
        let Some(slots) = profile
            .get_mut("subtitles")
            .and_then(serde_json::Value::as_array_mut)
        else {
            continue;
        };
        for slot in slots {
            let Some(slot) = slot.as_object_mut() else {
                continue;
            };
            let Some(old) = slot.remove("onlyWithoutFull") else {
                continue;
            };
            let is_sdh = slot.get("kind").and_then(serde_json::Value::as_str) == Some("sdh");
            if old.as_bool() != Some(true) || !is_sdh {
                continue;
            }
            let conditions = slot
                .entry("conditions")
                .or_insert_with(|| serde_json::Value::Array(Vec::new()));
            if let Some(list) = conditions.as_array_mut()
                && !list.contains(&condition)
            {
                list.push(condition.clone());
            }
        }
    }
}

/// The names mkvmerge (v103) gives video codecs, from its codec table: a stored codec name that
/// is one of them goes to the video list when the one list is split (D92).
const MKVMERGE_VIDEO_CODECS: &[&str] = &[
    "AV1",
    "AVC/H.264/MPEG-4p10",
    "Bitfields",
    "Cinepak",
    "Dirac",
    "HEVC/H.265/MPEG-H",
    "MPEG-1/2",
    "MPEG-4p2",
    "ProRes",
    "RLE4",
    "RLE8",
    "RealVideo",
    "Sorenson v1",
    "Sorenson v3",
    "Theora",
    "Uncompressed",
    "VC-1",
    "VP8",
    "VP9",
];

/// Splits the one list of codec names from before D92 (`naming.codecs`) into `videoCodecs` and
/// `audioCodecs`: a known video codec of mkvmerge goes to the video list, every other row (the
/// defaults were all audio) to the audio list, each in its old order. Rows stay as they were; the
/// check after loading refuses what it refused before.
fn migrate_codec_names(rules: &mut serde_json::Value) {
    let Some(naming) = rules
        .get_mut("naming")
        .and_then(serde_json::Value::as_object_mut)
    else {
        return;
    };
    let Some(codecs) = naming.remove("codecs") else {
        return;
    };
    // Lists in the current form win; the old one then had no use.
    if naming.contains_key("videoCodecs") || naming.contains_key("audioCodecs") {
        return;
    }
    let is_video = |pair: &serde_json::Value| {
        pair.get(0)
            .and_then(serde_json::Value::as_str)
            .is_some_and(|codec| {
                MKVMERGE_VIDEO_CODECS
                    .iter()
                    .any(|video| video.eq_ignore_ascii_case(codec.trim()))
            })
    };
    let (video, audio): (Vec<_>, Vec<_>) = codecs
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .partition(is_video);
    naming.insert("videoCodecs".to_owned(), serde_json::Value::Array(video));
    naming.insert("audioCodecs".to_owned(), serde_json::Value::Array(audio));
}

/// Turns stored rules from before D45 into the current form: the old ranked format names
/// (`formatPriority`) and codec → format pairs (`formats`) become one ordered list. Pairs follow
/// the rank of their format, unranked pairs come after them in their old order; ranked formats no
/// codec led to (like "SSA", which mkvmerge reports as "SubStationAlpha") had no effect and go.
fn migrate_format_priority(rules: &mut serde_json::Value) {
    let Some(duplicates) = rules
        .get_mut("subtitleDuplicates")
        .and_then(serde_json::Value::as_object_mut)
    else {
        return;
    };
    let Some(priority) = duplicates.remove("formatPriority") else {
        return;
    };
    let ranked: Vec<String> = priority
        .as_array()
        .map(|list| {
            list.iter()
                .filter_map(|f| f.as_str().map(str::to_lowercase))
                .collect()
        })
        .unwrap_or_default();
    let pairs: Vec<serde_json::Value> = duplicates
        .get("formats")
        .and_then(serde_json::Value::as_array)
        .cloned()
        .unwrap_or_default();
    let format_of = |pair: &serde_json::Value| {
        pair.get(1)
            .and_then(serde_json::Value::as_str)
            .map(str::to_lowercase)
    };
    let rank_of = |pair: &serde_json::Value| {
        format_of(pair)
            .and_then(|f| ranked.iter().position(|r| *r == f))
            .unwrap_or(usize::MAX)
    };
    let mut ordered: Vec<(usize, usize, serde_json::Value)> = pairs
        .into_iter()
        .enumerate()
        .map(|(i, pair)| (rank_of(&pair), i, pair))
        .collect();
    ordered.sort_by_key(|(rank, i, _)| (*rank, *i));
    duplicates.insert(
        "formats".to_owned(),
        serde_json::Value::Array(ordered.into_iter().map(|(_, _, pair)| pair).collect()),
    );
}

/// How a video track is named (D24).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum VideoNaming {
    /// The file name without its extension.
    FileName,
    /// A template with `{language}`.
    Template(String),
    /// The name in the file stays.
    Keep,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SubtitleTemplates {
    pub forced: String,
    pub full: String,
    pub sdh: String,
    pub commentary: String,
}

impl SubtitleTemplates {
    pub fn for_kind(&self, kind: SubtitleKind) -> &str {
        match kind {
            SubtitleKind::Forced => &self.forced,
            SubtitleKind::Full => &self.full,
            SubtitleKind::Sdh => &self.sdh,
            SubtitleKind::Commentary => &self.commentary,
        }
    }
}

/// Track names the rules propose (D24). Templates take `{language}` (English name), and for audio
/// also `{type}` (SDH, Commentary from the flags), `{codec}` and `{channels}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Naming {
    pub video: VideoNaming,
    pub audio: String,
    pub subtitles: SubtitleTemplates,
    /// Channel count → label ("6" → "5.1"); other counts show as "N ch".
    pub channels: Vec<(u32, String)>,
    /// mkvmerge's name of a video codec → label ("HEVC/H.265/MPEG-H" → "HEVC"); other video
    /// codecs keep mkvmerge's name (D92).
    pub video_codecs: Vec<(String, String)>,
    /// mkvmerge's name of an audio codec → label ("AC-3" → "AC3"); other audio codecs keep
    /// mkvmerge's name (D92).
    pub audio_codecs: Vec<(String, String)>,
    /// `{language}` leaves out the region ("English" for `en-US`) unless the file has the same
    /// language in another region among tracks of the same kind (D179). A script always stays.
    /// Rules stored before the switch existed have it on.
    #[serde(default = "on")]
    pub regions_only_when_needed: bool,
    /// Languages whose region `{language}` always shows, such as `pt-BR` (D179); each with a
    /// region, in canonical form.
    #[serde(default)]
    pub regions_always: Vec<LanguageTag>,
}

impl Naming {
    /// Whether `{language}` shows the region of `tag` (D179): always with the switch off or for a
    /// language in `regions_always`, else when `needed` (the file has another region of it).
    pub fn shows_region(&self, tag: &LanguageTag, needed: bool) -> bool {
        !self.regions_only_when_needed
            || needed
            || self.regions_always.iter().any(|always| always.covers(tag))
    }

    pub fn channels_label(&self, count: u32) -> String {
        self.channels
            .iter()
            .find(|(n, _)| *n == count)
            .map_or_else(|| format!("{count} ch"), |(_, label)| label.clone())
    }

    /// The name of `codec` for a track of `kind`, from the list of that kind; subtitles (their
    /// formats are elsewhere, D45) and other tracks keep mkvmerge's name.
    pub fn codec_label(&self, kind: TrackKind, codec: &str) -> String {
        let names = match kind {
            TrackKind::Video => &self.video_codecs,
            TrackKind::Audio => &self.audio_codecs,
            TrackKind::Subtitles | TrackKind::Other => return codec.to_owned(),
        };
        names
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(codec))
            .map_or_else(|| codec.to_owned(), |(_, label)| label.clone())
    }
}

impl RuleSet {
    /// The rules as the editor sends them or the database holds them, checked: profile names
    /// trimmed, not empty and unique; every language a code `LanguageTag::from_input` accepts, in
    /// canonical form (`ger` becomes `de`). Read JSON bypasses that form, hence the check. A
    /// profile's `preset` must name a default profile, each at most once. Of several default
    /// slots of one kind in a profile only the first stays one, as the editor allows (one default
    /// track per kind, as in the old app).
    pub fn checked(mut self) -> Result<RuleSet, AppError> {
        let known: Vec<String> = RuleSet::default()
            .profiles
            .into_iter()
            .filter_map(|p| p.preset)
            .collect();
        let mut presets: Vec<&str> = Vec::new();
        for profile in &self.profiles {
            let Some(preset) = profile.preset.as_deref() else {
                continue;
            };
            if !known.iter().any(|k| k == preset) || presets.contains(&preset) {
                return Err(AppError::InvalidInput(format!(
                    "Profile \"{}\" claims to be the default profile \"{preset}\", which is \
                     unknown or claimed twice.",
                    profile.name.trim()
                )));
            }
            presets.push(preset);
        }
        let mut names: Vec<String> = Vec::new();
        for profile in &mut self.profiles {
            profile.name = profile.name.trim().to_owned();
            if profile.name.is_empty() {
                return Err(AppError::InvalidInput(
                    "Every profile needs a name.".to_owned(),
                ));
            }
            let lower = profile.name.to_lowercase();
            if names.contains(&lower) {
                return Err(AppError::InvalidInput(format!(
                    "There are two profiles named \"{}\". Give each profile its own name.",
                    profile.name
                )));
            }
            names.push(lower);
            let in_profile = |e: AppError| match e {
                AppError::InvalidInput(message) => {
                    AppError::InvalidInput(format!("Profile \"{}\": {message}", profile.name))
                }
                other => other,
            };
            let mut languages: Vec<LanguageTag> = Vec::new();
            for tag in &profile.original_languages {
                let tag = LanguageTag::from_input(tag.as_str()).map_err(in_profile)?;
                if !languages.contains(&tag) {
                    languages.push(tag);
                }
            }
            profile.original_languages = languages;
            // A switched-off slot is never the default slot (D139).
            for slot in &mut profile.audio {
                slot.default &= slot.enabled;
            }
            for slot in &mut profile.subtitles {
                slot.default &= slot.enabled;
            }
            keep_first_default(profile.audio.iter_mut().map(|s| &mut s.default));
            keep_first_default(profile.subtitles.iter_mut().map(|s| &mut s.default));
            for (i, slot) in profile.audio.iter_mut().enumerate() {
                let what = format!("audio slot {}", i + 1);
                for (n, condition) in slot.conditions.iter_mut().enumerate() {
                    checked_condition_language(&mut condition.language, &what, n)
                        .map_err(in_profile)?;
                }
                dedup_in_order(&mut slot.conditions);
            }
            for (i, slot) in profile.subtitles.iter_mut().enumerate() {
                let what = format!("subtitle slot {}", i + 1);
                for (n, condition) in slot.conditions.iter_mut().enumerate() {
                    checked_condition_language(&mut condition.language, &what, n)
                        .map_err(in_profile)?;
                }
                dedup_in_order(&mut slot.conditions);
            }
            let slots = profile
                .audio
                .iter_mut()
                .map(|s| &mut s.language)
                .chain(profile.subtitles.iter_mut().map(|s| &mut s.language));
            for language in slots {
                if let LanguageRef::Code(tag) = language {
                    *tag = LanguageTag::from_input(tag.as_str()).map_err(in_profile)?;
                }
            }
        }
        for (i, mapping) in self.language_mappings.iter_mut().enumerate() {
            let what = format!("Same language {}", i + 1);
            mapping.language = LanguageTag::from_input(mapping.language.as_str())
                .map_err(|e| prefixed(e, &what))?;
            for code in &mut mapping.codes {
                *code = LanguageTag::from_input(code.as_str()).map_err(|e| prefixed(e, &what))?;
            }
            dedup_in_order(&mut mapping.codes);
            let what = format!("{what} ({})", mapping.language);
            if mapping.codes.is_empty() {
                return Err(AppError::InvalidInput(format!(
                    "{what} has no code, so it changes nothing. Add a code or remove the row."
                )));
            }
            if mapping.codes.contains(&mapping.language) {
                return Err(AppError::InvalidInput(format!(
                    "{what}: {} is the language itself. Remove it from the codes.",
                    mapping.language
                )));
            }
        }
        let mappings = &self.language_mappings;
        for (i, mapping) in mappings.iter().enumerate() {
            let what = format!("Same language {} ({})", i + 1, mapping.language);
            for code in &mapping.codes {
                if let Some(earlier) = mappings.iter().take(i).position(|m| m.codes.contains(code))
                {
                    return Err(AppError::InvalidInput(format!(
                        "{what}: {code} is in row {} too. Remove it from one of the rows.",
                        earlier + 1
                    )));
                }
            }
            if let Some(then) = mapping.language.mapped(mappings) {
                return Err(AppError::InvalidInput(format!(
                    "{what}: {} itself counts as {}. Enter {} on the left.",
                    mapping.language, then.tag, then.tag
                )));
            }
        }
        // A profile naming a mapped code would never apply: no track has it any more.
        for profile in &self.profiles {
            let slots = profile
                .audio
                .iter()
                .map(|s| &s.language)
                .chain(profile.subtitles.iter().map(|s| &s.language))
                .filter_map(|l| match l {
                    LanguageRef::Code(tag) => Some(tag),
                    LanguageRef::Original => None,
                });
            let conditions = profile
                .audio
                .iter()
                .flat_map(|s| s.conditions.iter().map(|c| &c.language))
                .chain(
                    profile
                        .subtitles
                        .iter()
                        .flat_map(|s| s.conditions.iter().map(|c| &c.language)),
                )
                .filter_map(|l| match l {
                    ConditionLanguage::Code(tag) => Some(tag),
                    ConditionLanguage::Slot | ConditionLanguage::Original => None,
                });
            let named = profile
                .original_languages
                .iter()
                .chain(slots)
                .chain(conditions);
            for tag in named {
                if let Some(found) = tag.mapped(mappings) {
                    let to = found.tag;
                    return Err(AppError::InvalidInput(format!(
                        "Profile \"{}\": {tag} counts as {to} (Same language), so no track has \
                         it. Use {to}.",
                        profile.name
                    )));
                }
            }
        }

        for (i, correction) in self.language_corrections.iter_mut().enumerate() {
            let what = format!("Language correction {}", i + 1);
            correction.language = LanguageTag::from_input(correction.language.as_str())
                .map_err(|e| prefixed(e, &what))?;
            correction.keywords = checked_words(std::mem::take(&mut correction.keywords), &what)?;
            if correction.keywords.is_empty() {
                return Err(AppError::InvalidInput(format!(
                    "{what} ({}) has no keyword, so it matches nothing. Add a keyword or remove \
                     the rule.",
                    correction.language
                )));
            }
        }

        let keywords = &mut self.keywords;
        keywords.forced = checked_words(std::mem::take(&mut keywords.forced), "Forced keywords")?;
        keywords.sdh = checked_words(std::mem::take(&mut keywords.sdh), "SDH keywords")?;
        keywords.commentary = checked_words(
            std::mem::take(&mut keywords.commentary),
            "Commentary keywords",
        )?;

        let share = self.forced_by_cues.max_percent;
        if !(1..=100).contains(&share) {
            return Err(AppError::InvalidInput(format!(
                "Forced by cue count: the share must be between 1 and 100 %, not {share} %. To \
                 turn the rule off, use its switch."
            )));
        }

        let duplicates = &mut self.subtitle_duplicates;
        duplicates.dub_keywords = checked_words(
            std::mem::take(&mut duplicates.dub_keywords),
            "Words that remove a subtitle",
        )?;
        checked_codec_pairs(&mut duplicates.formats, "Subtitle formats", "format")?;
        self.audio_formats =
            checked_words(std::mem::take(&mut self.audio_formats), "Audio formats")?;

        let naming = &mut self.naming;
        if let VideoNaming::Template(template) = &naming.video {
            check_placeholders(template, VIDEO_PLACEHOLDERS, "Video template")?;
        }
        check_placeholders(&naming.audio, AUDIO_PLACEHOLDERS, "Audio template")?;
        for kind in [
            SubtitleKind::Forced,
            SubtitleKind::Full,
            SubtitleKind::Sdh,
            SubtitleKind::Commentary,
        ] {
            check_placeholders(
                naming.subtitles.for_kind(kind),
                SUBTITLE_PLACEHOLDERS,
                &format!("{} subtitle template", kind.label()),
            )?;
        }
        let mut counts: Vec<u32> = Vec::new();
        for (i, (count, label)) in naming.channels.iter_mut().enumerate() {
            *label = label.trim().to_owned();
            if *count == 0 || label.is_empty() {
                return Err(AppError::InvalidInput(format!(
                    "Channel names, row {}: give a channel count of at least 1 and a name.",
                    i + 1
                )));
            }
            // `channels_label` takes the first row for a count; a second one would never apply.
            if counts.contains(count) {
                return Err(AppError::InvalidInput(format!(
                    "Channel names: {count} channels are listed twice. Keep one row for them."
                )));
            }
            counts.push(*count);
        }
        checked_codec_pairs(&mut naming.video_codecs, "Video codec names", "name")?;
        checked_codec_pairs(&mut naming.audio_codecs, "Audio codec names", "name")?;
        let mut always: Vec<LanguageTag> = Vec::with_capacity(naming.regions_always.len());
        for tag in &naming.regions_always {
            let what = "Always show the region for";
            let tag = LanguageTag::from_input(tag.as_str()).map_err(|e| prefixed(e, what))?;
            if tag.region().is_none() {
                return Err(AppError::InvalidInput(format!(
                    "{what}: \"{tag}\" has no region. Use a code with one, such as pt-BR."
                )));
            }
            if always.contains(&tag) {
                return Err(AppError::InvalidInput(format!(
                    "{what}: \"{tag}\" is listed twice. Keep it once."
                )));
            }
            always.push(tag);
        }
        naming.regions_always = always;
        Ok(self)
    }
}

/// The placeholders a template of each track kind may use (D24, `proposal::name_by_rules`).
pub const VIDEO_PLACEHOLDERS: &[&str] = &["{language}"];
pub const AUDIO_PLACEHOLDERS: &[&str] = &["{language}", "{type}", "{codec}", "{channels}"];
pub const SUBTITLE_PLACEHOLDERS: &[&str] = &["{language}", "{format}"];

/// Refuses a `{…}` in `template` that is not one of `allowed`: it would stay in every name as
/// it is (a typo such as `{chanels}`). Braces without a closing one are plain text.
fn check_placeholders(template: &str, allowed: &[&str], what: &str) -> Result<(), AppError> {
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        let Some(length) = rest[start..].find('}') else {
            break;
        };
        let placeholder = &rest[start..=start + length];
        if !allowed.contains(&placeholder) {
            return Err(AppError::InvalidInput(format!(
                "{what}: unknown placeholder {placeholder}. Use {}.",
                or_list(allowed)
            )));
        }
        rest = &rest[start + length + 1..];
    }
    Ok(())
}

/// "a", "a or b", "a, b or c".
fn or_list(items: &[&str]) -> String {
    match items {
        [] => String::new(),
        [only] => (*only).to_owned(),
        [init @ .., last] => format!("{} or {last}", init.join(", ")),
    }
}

/// Rows of mkvmerge codec → name: both trimmed and not empty, each codec once (ignoring case).
/// The lookups take the first row for a codec, so a second one would never apply.
fn checked_codec_pairs(
    pairs: &mut [(String, String)],
    what: &str,
    second: &str,
) -> Result<(), AppError> {
    let mut codecs: Vec<String> = Vec::new();
    for (i, (codec, name)) in pairs.iter_mut().enumerate() {
        *codec = codec.trim().to_owned();
        *name = name.trim().to_owned();
        if codec.is_empty() || name.is_empty() {
            return Err(AppError::InvalidInput(format!(
                "{what}, row {}: give both the codec as mkvmerge reports it and the {second}.",
                i + 1
            )));
        }
        let lower = codec.to_lowercase();
        if codecs.contains(&lower) {
            return Err(AppError::InvalidInput(format!(
                "{what}: the codec \"{codec}\" is listed twice. Keep one row for it."
            )));
        }
        codecs.push(lower);
    }
    Ok(())
}

/// Leaves only the first set flag set: one default slot per kind in a profile.
fn keep_first_default<'a>(flags: impl Iterator<Item = &'a mut bool>) {
    let mut seen = false;
    for flag in flags {
        if *flag && seen {
            *flag = false;
        }
        seen |= *flag;
    }
}

/// A condition's language code in canonical form (`ger` becomes `de`); an empty or unknown code is
/// refused, naming the slot (`what`) and the condition (`n`, from 0).
fn checked_condition_language(
    language: &mut ConditionLanguage,
    what: &str,
    n: usize,
) -> Result<(), AppError> {
    let ConditionLanguage::Code(tag) = language else {
        return Ok(());
    };
    let what = format!("{what}, condition {}", n + 1);
    if tag.as_str().trim().is_empty() {
        return Err(AppError::InvalidInput(format!(
            "{what} has no language code. Enter one, such as de, or remove the condition."
        )));
    }
    *tag = LanguageTag::from_input(tag.as_str()).map_err(|e| prefixed(e, &what))?;
    Ok(())
}

/// Drops later copies of an item, keeping the first in its place.
fn dedup_in_order<T: PartialEq>(items: &mut Vec<T>) {
    let mut kept: Vec<T> = Vec::with_capacity(items.len());
    for item in items.drain(..) {
        if !kept.contains(&item) {
            kept.push(item);
        }
    }
    *items = kept;
}

/// A list of words from the editor: trimmed, duplicates (ignoring case) dropped, the first kept.
/// An empty word is refused, since it would match nothing.
fn checked_words(words: Vec<String>, what: &str) -> Result<Vec<String>, AppError> {
    let mut checked: Vec<String> = Vec::new();
    for word in words {
        let word = word.trim().to_owned();
        if word.is_empty() {
            return Err(AppError::InvalidInput(format!(
                "{what}: an empty entry matches nothing. Remove it."
            )));
        }
        if !checked
            .iter()
            .any(|w| w.to_lowercase() == word.to_lowercase())
        {
            checked.push(word);
        }
    }
    Ok(checked)
}

/// Puts `what` in front of the message of an `InvalidInput` error.
fn prefixed(error: AppError, what: &str) -> AppError {
    match error {
        AppError::InvalidInput(message) => AppError::InvalidInput(format!("{what}: {message}")),
        other => other,
    }
}

impl Default for RuleSet {
    fn default() -> Self {
        let en = code("en");
        let de = code("de");
        RuleSet {
            profiles: vec![
                Profile {
                    name: "English original".to_owned(),
                    preset: Some("english".to_owned()),
                    original_languages: vec![tag("en")],
                    audio: vec![audio(en.clone(), true), audio(de.clone(), false)],
                    subtitles: vec![
                        subtitle(en.clone(), SubtitleKind::Forced, true),
                        subtitle(de.clone(), SubtitleKind::Forced, false),
                        subtitle(de.clone(), SubtitleKind::Full, false),
                        subtitle(en.clone(), SubtitleKind::Sdh, false),
                        subtitle(de.clone(), SubtitleKind::Sdh, false),
                        subtitle(en.clone(), SubtitleKind::Commentary, false),
                        subtitle(en.clone(), SubtitleKind::Full, false),
                    ],
                },
                Profile {
                    name: "German original".to_owned(),
                    preset: Some("german".to_owned()),
                    original_languages: vec![tag("de")],
                    audio: vec![audio(de.clone(), true)],
                    subtitles: vec![
                        subtitle(de.clone(), SubtitleKind::Forced, true),
                        subtitle(de.clone(), SubtitleKind::Full, false),
                        subtitle(de.clone(), SubtitleKind::Sdh, false),
                        subtitle(de.clone(), SubtitleKind::Commentary, false),
                    ],
                },
                Profile {
                    name: "Other original".to_owned(),
                    preset: Some("other".to_owned()),
                    original_languages: Vec::new(),
                    audio: vec![audio(LanguageRef::Original, true), audio(de.clone(), false)],
                    subtitles: vec![
                        subtitle(de.clone(), SubtitleKind::Full, true),
                        subtitle(en.clone(), SubtitleKind::Full, false),
                        subtitle(de.clone(), SubtitleKind::Sdh, false),
                        subtitle(en.clone(), SubtitleKind::Sdh, false),
                        subtitle(de, SubtitleKind::Commentary, false),
                        subtitle(en, SubtitleKind::Commentary, false),
                    ],
                },
            ],
            unlisted: Unlisted::Remove,
            keywords: Keywords {
                forced: words(&["forced", "forced subtitles"]),
                sdh: words(&[
                    "sdh",
                    "hearing impaired",
                    "captions",
                    "cc",
                    "subtitles for the deaf",
                ]),
                commentary: words(&[
                    "commentary",
                    "comment",
                    "director",
                    "audio description",
                    "descr",
                    "narration",
                ]),
            },
            forced_by_cues: ForcedByCues {
                enabled: true,
                max_percent: 20,
                min_reference: 100,
            },
            // The user's naming in the old app: file name as video title, templates for audio
            // and subtitles, the old app's channel and format names; `{type}` as the old app
            // inserted it with "rename from flag".
            naming: Naming {
                video: VideoNaming::FileName,
                audio: "{language} {type} {codec} {channels}".to_owned(),
                subtitles: SubtitleTemplates {
                    forced: "Forced {language}".to_owned(),
                    full: "Full {language}".to_owned(),
                    sdh: "SDH {language}".to_owned(),
                    commentary: "Commentary {language}".to_owned(),
                },
                channels: [
                    (1, "1.0"),
                    (2, "2.0"),
                    (3, "2.1"),
                    (4, "4.0"),
                    (5, "5.0"),
                    (6, "5.1"),
                    (7, "6.1"),
                    (8, "7.1"),
                    (12, "7.1.4"),
                ]
                .into_iter()
                .map(|(n, label)| (n, label.to_owned()))
                .collect(),
                // Video codecs keep mkvmerge's names unless the user names them.
                video_codecs: Vec::new(),
                audio_codecs: [
                    ("AC-3", "AC3"),
                    ("E-AC-3", "EAC3"),
                    ("E-AC-3 Atmos", "EAC3 Atmos"),
                    ("TrueHD Atmos", "TrueHD Atmos"),
                    ("DTS-HD Master Audio", "DTS-HD MA"),
                    ("DTS-HD High Resolution Audio", "DTS-HD HRA"),
                    ("DTS-HD Master Audio / DTS:X", "DTS-HD MA + DTS:X"),
                    ("MP3", "MP3"),
                    ("MP2", "MP2"),
                ]
                .into_iter()
                .map(|(codec, label)| (codec.to_owned(), label.to_owned()))
                .collect(),
                regions_only_when_needed: true,
                regions_always: Vec::new(),
            },
            // The user's language correction and duplicate handling in the old app.
            language_corrections: [
                ("en", &["english", "eng"][..]),
                ("de", &["german", "deutsch", "ger", "deu"]),
                ("fr", &["french", "francais", "français", "fre", "fra"]),
                ("es", &["spanish", "espanol", "español", "spa"]),
                ("it", &["italian", "italiano", "ita"]),
                ("ja", &["japanese", "jpn"]),
            ]
            .into_iter()
            .map(|(language, keywords)| LanguageCorrection {
                keywords: words(keywords),
                language: tag(language),
            })
            .collect(),
            // The Norwegian written forms as Norwegian (TMDB names "no"), and retired codes.
            language_mappings: [
                ("no", &["nb", "nn"][..]),
                ("he", &["iw"]),
                ("id", &["in"]),
                ("yi", &["ji"]),
            ]
            .into_iter()
            .map(|(language, codes)| LanguageMapping {
                language: tag(language),
                codes: codes.iter().map(|c| tag(c)).collect(),
            })
            .collect(),
            subtitle_duplicates: SubtitleDuplicates {
                dub_keywords: words(&["(dub)", "dubbed", "dubtitle"]),
                // Best first. mkvmerge reports ASS and SSA both as "SubStationAlpha"; both count
                // as ASS.
                formats: [
                    ("SubRip/SRT", "SRT"),
                    ("SubStationAlpha", "ASS"),
                    ("HDMV PGS", "PGS"),
                    ("VobSub", "VobSub"),
                ]
                .into_iter()
                .map(|(codec, format)| (codec.to_owned(), format.to_owned()))
                .collect(),
            },
            // Best first (D184): lossless with objects, lossless, lossy with objects, then the
            // lossy codecs by their bit rate.
            audio_formats: words(&[
                "TrueHD Atmos",
                "DTS-HD Master Audio / DTS:X",
                "TrueHD",
                "DTS-HD Master Audio",
                "FLAC",
                "PCM",
                "ALAC",
                "E-AC-3 Atmos",
                "DTS-HD High Resolution Audio",
                "DTS-ES",
                "DTS",
                "E-AC-3",
                "AC-3",
                "AAC",
                "Opus",
                "Vorbis",
                "MP3",
                "MP2",
            ]),
        }
    }
}

/// The defaults name tags already in canonical form (a test checks that).
fn tag(code: &'static str) -> LanguageTag {
    LanguageTag::canonical(code)
}

fn code(code: &'static str) -> LanguageRef {
    LanguageRef::Code(tag(code))
}

fn audio(language: LanguageRef, default: bool) -> AudioSlot {
    AudioSlot {
        language,
        default,
        conditions: Vec::new(),
        enabled: true,
        best_only: false,
    }
}

/// A default subtitle slot; SDH slots keep their tracks only without a Full one in their language
/// (D129, as a condition since D137).
fn subtitle(language: LanguageRef, kind: SubtitleKind, default: bool) -> SubtitleSlot {
    let conditions = if kind == SubtitleKind::Sdh {
        vec![SubtitleCondition {
            language: ConditionLanguage::Slot,
            kind: ConditionKind::Full,
        }]
    } else {
        Vec::new()
    };
    SubtitleSlot {
        language,
        kind,
        default,
        conditions,
        enabled: true,
    }
}

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|w| (*w).to_owned()).collect()
}

/// True if `keyword` appears in `text` as a whole word (not next to a letter or digit), ignoring
/// case: "cc" matches "English CC" but not "Soccer".
pub fn contains_word(text: &str, keyword: &str) -> bool {
    let text = text.to_lowercase();
    let keyword = keyword.trim().to_lowercase();
    if keyword.is_empty() {
        return false;
    }
    let is_word_char = |c: char| c.is_alphanumeric();
    text.match_indices(&keyword).any(|(start, found)| {
        let before = text[..start].chars().next_back();
        let after = text[start + found.len()..].chars().next();
        !before.is_some_and(is_word_char) && !after.is_some_and(is_word_char)
    })
}

/// The first keyword of `keywords` in `text`, for the reason shown to the user.
pub fn find_keyword<'k>(text: &str, keywords: &'k [String]) -> Option<&'k str> {
    keywords
        .iter()
        .map(String::as_str)
        .find(|k| contains_word(text, k))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_defaults_have_a_fallback_profile_last() {
        let rules = RuleSet::default();
        let names: Vec<_> = rules.profiles.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(
            names,
            ["English original", "German original", "Other original"]
        );
        assert!(rules.profiles[2].original_languages.is_empty());
        assert_eq!(rules.profiles[0].original_languages[0].as_str(), "en");
    }

    #[test]
    fn the_defaults_name_canonical_tags() {
        let rules = RuleSet::default();
        let mut tags: Vec<&LanguageTag> = Vec::new();
        for profile in &rules.profiles {
            tags.extend(&profile.original_languages);
            let slots = profile
                .audio
                .iter()
                .map(|s| &s.language)
                .chain(profile.subtitles.iter().map(|s| &s.language));
            tags.extend(slots.filter_map(|l| match l {
                LanguageRef::Code(tag) => Some(tag),
                LanguageRef::Original => None,
            }));
        }
        tags.extend(rules.language_corrections.iter().map(|c| &c.language));
        tags.extend(
            rules
                .language_mappings
                .iter()
                .flat_map(|m| std::iter::once(&m.language).chain(&m.codes)),
        );
        assert!(!tags.is_empty());
        for tag in tags {
            assert_eq!(LanguageTag::parse(tag.as_str()).as_ref(), Some(tag));
        }
    }

    #[test]
    fn keywords_match_whole_words_only() {
        assert!(contains_word("English CC", "cc"));
        assert!(contains_word("English (SDH)", "sdh"));
        assert!(contains_word("Director's Commentary", "director"));
        assert!(contains_word("FORCED", "forced"));
        assert!(contains_word(
            "English Forced Subtitles",
            "forced subtitles"
        ));
        assert!(!contains_word("Soccer", "cc"));
        assert!(!contains_word("Accented", "cc"));
        assert!(!contains_word("Description", "descr"));
        assert!(!contains_word("anything", " "));
    }

    #[test]
    fn the_defaults_survive_json_and_the_check() {
        let rules = RuleSet::default();
        let json = serde_json::to_string(&rules).unwrap();
        let back: RuleSet = serde_json::from_str(&json).unwrap();
        assert_eq!(back, rules);
        assert_eq!(back.checked().unwrap(), rules);
        // The shapes the editor sends.
        assert!(json.contains(r#""language":{"code":"en"}"#), "{json}");
        assert!(json.contains(r#""language":"original""#), "{json}");
        assert!(json.contains(r#""video":"fileName""#), "{json}");
    }

    fn no_full_in_slot_language() -> SubtitleCondition {
        SubtitleCondition {
            language: ConditionLanguage::Slot,
            kind: ConditionKind::Full,
        }
    }

    #[test]
    fn slots_without_conditions_keep_their_tracks_and_sdh_defaults_need_no_full() {
        // Saved without the field (before D129 and D137): no condition, the slot keeps as before.
        let old: SubtitleSlot =
            serde_json::from_str(r#"{"language":"original","kind":"sdh","default":false}"#)
                .unwrap();
        assert!(old.conditions.is_empty());
        let old: AudioSlot =
            serde_json::from_str(r#"{"language":"original","default":true}"#).unwrap();
        assert!(old.conditions.is_empty());
        // The defaults: "no Full in the slot's language" on every SDH slot, nothing elsewhere.
        let defaults = RuleSet::default();
        let slots: Vec<&SubtitleSlot> = defaults
            .profiles
            .iter()
            .flat_map(|p| &p.subtitles)
            .collect();
        assert!(slots.iter().any(|s| s.kind == SubtitleKind::Sdh));
        for slot in slots {
            let expected = if slot.kind == SubtitleKind::Sdh {
                vec![no_full_in_slot_language()]
            } else {
                Vec::new()
            };
            assert_eq!(slot.conditions, expected);
        }
        assert!(
            defaults
                .profiles
                .iter()
                .flat_map(|p| &p.audio)
                .all(|s| s.conditions.is_empty())
        );
    }

    #[test]
    fn stored_only_without_full_becomes_a_condition() {
        let mut stored = serde_json::json!({ "profiles": [{
            "name": "Mine",
            "originalLanguages": [],
            "audio": [{ "language": "original", "default": true }],
            "subtitles": [
                { "language": { "code": "en" }, "kind": "sdh", "default": false, "onlyWithoutFull": true },
                { "language": "original", "kind": "sdh", "default": false, "onlyWithoutFull": false },
                // Only SDH slots had it; the old check cleared it elsewhere.
                { "language": { "code": "de" }, "kind": "full", "default": false, "onlyWithoutFull": true },
                // Already migrated by hand or twice: not doubled.
                { "language": { "code": "de" }, "kind": "sdh", "default": false, "onlyWithoutFull": true,
                  "conditions": [{ "language": "slot", "kind": "full" }] },
            ],
        }]});
        migrate_stored(&mut stored);
        assert!(!stored.to_string().contains("onlyWithoutFull"), "{stored}");
        let rules: RuleSet = serde_json::from_value(stored).unwrap();
        let rules = rules.checked().unwrap();
        let conditions: Vec<&Vec<SubtitleCondition>> = rules.profiles[0]
            .subtitles
            .iter()
            .map(|s| &s.conditions)
            .collect();
        assert_eq!(
            conditions,
            [
                &vec![no_full_in_slot_language()],
                &vec![],
                &vec![],
                &vec![no_full_in_slot_language()],
            ]
        );
        // Current rules stay as they are.
        let mut current = serde_json::to_value(RuleSet::default()).unwrap();
        let before = current.clone();
        migrate_stored(&mut current);
        assert_eq!(current, before);
    }

    #[test]
    fn the_check_writes_condition_codes_in_canonical_form_once() {
        let mut rules = RuleSet::default();
        let ger = ConditionLanguage::Code(LanguageTag::canonical("ger"));
        rules.profiles[2].audio[1].conditions = vec![
            AudioCondition {
                language: ger.clone(),
            },
            AudioCondition {
                language: ConditionLanguage::Code(LanguageTag::canonical("de")),
            },
        ];
        rules.profiles[2].subtitles[1].conditions = vec![
            SubtitleCondition {
                language: ger,
                kind: ConditionKind::FullOrSdh,
            },
            SubtitleCondition {
                language: ConditionLanguage::Original,
                kind: ConditionKind::Forced,
            },
        ];
        let checked = rules.checked().unwrap();
        let de = ConditionLanguage::Code(LanguageTag::canonical("de"));
        assert_eq!(
            checked.profiles[2].audio[1].conditions,
            [AudioCondition {
                language: de.clone()
            }]
        );
        assert_eq!(
            checked.profiles[2].subtitles[1].conditions,
            [
                SubtitleCondition {
                    language: de,
                    kind: ConditionKind::FullOrSdh,
                },
                SubtitleCondition {
                    language: ConditionLanguage::Original,
                    kind: ConditionKind::Forced,
                },
            ]
        );
    }

    #[test]
    fn the_check_refuses_a_condition_without_or_with_a_wrong_code() {
        let mut rules = RuleSet::default();
        rules.profiles[2].subtitles[1].conditions = vec![SubtitleCondition {
            language: ConditionLanguage::Code(LanguageTag::canonical("")),
            kind: ConditionKind::FullOrSdh,
        }];
        let Err(AppError::InvalidInput(message)) = rules.checked() else {
            panic!("an empty code passed the check");
        };
        assert_eq!(
            message,
            "Profile \"Other original\": subtitle slot 2, condition 1 has no language code. \
             Enter one, such as de, or remove the condition."
        );
        let mut rules = RuleSet::default();
        rules.profiles[2].audio[0].conditions = vec![AudioCondition {
            language: ConditionLanguage::Code(LanguageTag::canonical("German")),
        }];
        let Err(AppError::InvalidInput(message)) = rules.checked() else {
            panic!("a word passed the check");
        };
        assert!(
            message.starts_with("Profile \"Other original\": audio slot 1, condition 1: "),
            "{message}"
        );
    }

    #[test]
    fn conditions_have_the_shapes_the_editor_sends() {
        let mut rules = RuleSet::default();
        rules.profiles[2].subtitles[1].conditions = vec![SubtitleCondition {
            language: ConditionLanguage::Code(LanguageTag::canonical("de")),
            kind: ConditionKind::FullOrSdh,
        }];
        let json = serde_json::to_string(&rules).unwrap();
        assert!(
            json.contains(r#""conditions":[{"language":"slot","kind":"full"}]"#),
            "{json}"
        );
        assert!(
            json.contains(r#""conditions":[{"language":{"code":"de"},"kind":"fullOrSdh"}]"#),
            "{json}"
        );
    }

    #[test]
    fn best_only_is_off_unless_stored_on() {
        let stored = serde_json::json!({ "profiles": [{
            "name": "P", "originalLanguages": [],
            "audio": [
                { "language": "original", "default": true },
                { "language": { "code": "de" }, "default": false, "bestOnly": true },
            ],
            "subtitles": [],
        }]});
        let rules: RuleSet = serde_json::from_value(stored).unwrap();
        assert!(!rules.profiles[0].audio[0].best_only);
        assert!(rules.profiles[0].audio[1].best_only);
        let json = serde_json::to_value(&rules.profiles[0].audio[1]).unwrap();
        assert_eq!(json["bestOnly"], true);
        assert!(
            RuleSet::default()
                .profiles
                .iter()
                .all(|p| p.audio.iter().all(|s| !s.best_only))
        );
    }

    #[test]
    fn audio_formats_take_the_default_order_and_are_checked() {
        // Rules stored before D184 have no list: they get the default order.
        let stored: RuleSet =
            serde_json::from_value(serde_json::json!({ "profiles": [] })).unwrap();
        assert_eq!(stored.audio_formats, RuleSet::default().audio_formats);
        let rules = RuleSet::default();
        assert_eq!(rules.audio_rank("TrueHD Atmos"), Some(0));
        assert_eq!(rules.audio_rank("e-ac-3"), rules.audio_rank("E-AC-3"));
        assert!(rules.audio_rank("E-AC-3 Atmos") < rules.audio_rank("DTS"));
        assert!(rules.audio_rank("DTS") < rules.audio_rank("E-AC-3"));
        assert!(rules.audio_rank("E-AC-3") < rules.audio_rank("AC-3"));
        assert_eq!(rules.audio_rank("WavPack"), None);

        // The check trims, drops a second copy and refuses an empty row.
        let rules = RuleSet {
            audio_formats: vec![" AC-3 ".to_owned(), "ac-3".to_owned(), "DTS".to_owned()],
            ..RuleSet::default()
        };
        assert_eq!(rules.checked().unwrap().audio_formats, ["AC-3", "DTS"]);
        let mut rules = RuleSet::default();
        rules.audio_formats.push("  ".to_owned());
        match rules.checked() {
            Err(AppError::InvalidInput(message)) => {
                assert!(message.starts_with("Audio formats:"), "{message}");
            }
            other => panic!("should be refused: {other:?}"),
        }
    }

    #[test]
    fn slots_are_on_unless_stored_otherwise() {
        let stored = serde_json::json!({ "profiles": [{
            "name": "P", "originalLanguages": [],
            "audio": [{ "language": "original", "default": true }],
            "subtitles": [
                { "language": "original", "kind": "full", "default": false },
                { "language": "original", "kind": "sdh", "default": false, "enabled": false },
            ],
        }]});
        let rules: RuleSet = serde_json::from_value(stored).unwrap();
        let profile = &rules.profiles[0];
        assert!(profile.audio[0].enabled);
        assert!(profile.subtitles[0].enabled);
        assert!(!profile.subtitles[1].enabled);
        let json = serde_json::to_value(&profile.subtitles[1]).unwrap();
        assert_eq!(json["enabled"], false);
        assert!(RuleSet::default().profiles.iter().all(|p| {
            p.audio.iter().all(|s| s.enabled) && p.subtitles.iter().all(|s| s.enabled)
        }));
    }

    #[test]
    fn rules_that_switched_tracks_off_now_remove_them() {
        // Stored between D138/D139 and D183: Disable for tracks no slot takes, a met condition
        // that disabled, a slot switched off.
        let mut stored = serde_json::json!({
            "unlisted": "disable",
            "profiles": [{
                "name": "P", "originalLanguages": [],
                "audio": [{ "language": "original", "default": true, "whenMet": "disable",
                            "conditions": [{ "language": { "code": "de" } }] }],
                "subtitles": [
                    { "language": "original", "kind": "sdh", "default": false,
                      "enabled": false, "whenMet": "disable" },
                ],
            }],
        });
        migrate_stored(&mut stored);
        assert!(!stored.to_string().contains("whenMet"), "{stored}");
        let rules: RuleSet = serde_json::from_value(stored).unwrap();
        assert_eq!(rules.unlisted, Unlisted::Remove);
        let profile = &rules.profiles[0];
        assert_eq!(profile.audio[0].conditions.len(), 1, "conditions stay");
        assert!(
            !profile.subtitles[0].enabled,
            "a switched-off slot stays off"
        );
        // Keep stays keep.
        let mut keep = serde_json::json!({ "unlisted": "keep" });
        migrate_stored(&mut keep);
        assert_eq!(
            serde_json::from_value::<RuleSet>(keep).unwrap().unlisted,
            Unlisted::Keep
        );
    }

    #[test]
    fn a_switched_off_slot_is_never_the_default_slot() {
        let mut rules = RuleSet::default();
        let profile = &mut rules.profiles[0];
        profile.audio[0].default = true;
        profile.audio[0].enabled = false;
        profile.audio[1].default = true;
        profile.subtitles[0].default = true;
        profile.subtitles[0].enabled = false;
        let checked = rules.checked().unwrap();
        let profile = &checked.profiles[0];
        assert!(!profile.audio[0].default);
        // The next default slot stays one, since the first no longer is.
        assert!(profile.audio[1].default);
        assert!(!profile.subtitles[0].default);
    }

    #[test]
    fn the_switch_for_unlisted_tracks_becomes_a_choice() {
        let read = |mut stored: serde_json::Value| {
            migrate_stored(&mut stored);
            assert!(!stored.to_string().contains("removeUnlisted"), "{stored}");
            serde_json::from_value::<RuleSet>(stored).unwrap().unlisted
        };
        assert_eq!(
            read(serde_json::json!({ "removeUnlisted": true })),
            Unlisted::Remove
        );
        assert_eq!(
            read(serde_json::json!({ "removeUnlisted": false })),
            Unlisted::Keep
        );
        // Already the new form, or both: the choice stays.
        assert_eq!(
            read(serde_json::json!({ "unlisted": "keep" })),
            Unlisted::Keep
        );
        assert_eq!(
            read(serde_json::json!({ "removeUnlisted": true, "unlisted": "keep" })),
            Unlisted::Keep
        );
        // Neither: the default, as before the switch existed.
        assert_eq!(read(serde_json::json!({})), Unlisted::Remove);
        assert_eq!(RuleSet::default().unlisted, Unlisted::Remove);
        // Written only in the new form.
        let json = serde_json::to_value(RuleSet::default()).unwrap();
        assert_eq!(json["unlisted"], "remove");
        assert!(json.get("removeUnlisted").is_none());
    }

    #[test]
    fn missing_fields_take_the_defaults() {
        let rules: RuleSet = serde_json::from_str(r#"{"unlisted":"keep"}"#).unwrap();
        assert_eq!(rules.unlisted, Unlisted::Keep);
        assert_eq!(rules.profiles, RuleSet::default().profiles);
        assert_eq!(rules.naming, RuleSet::default().naming);
    }

    #[test]
    fn the_check_writes_codes_in_canonical_form() {
        let mut rules = RuleSet::default();
        rules.profiles[0].name = "  English original ".to_owned();
        rules.profiles[0].original_languages =
            vec![LanguageTag::canonical("eng"), LanguageTag::canonical("en")];
        rules.profiles[0].audio[1].language = LanguageRef::Code(LanguageTag::canonical("ger"));
        rules.profiles[2].subtitles[0].language =
            LanguageRef::Code(LanguageTag::canonical("pt_br"));
        let rules = rules.checked().unwrap();
        assert_eq!(rules.profiles[0].name, "English original");
        assert_eq!(rules.profiles[0].original_languages, [tag("en")]);
        assert_eq!(rules.profiles[0].audio[1].language, code("de"));
        assert_eq!(
            rules.profiles[2].subtitles[0].language,
            LanguageRef::Code(LanguageTag::canonical("pt-BR"))
        );
    }

    #[test]
    fn the_check_refuses_bad_names_and_codes() {
        let refused = |change: &dyn Fn(&mut RuleSet)| {
            let mut rules = RuleSet::default();
            change(&mut rules);
            match rules.checked() {
                Err(AppError::InvalidInput(message)) => message,
                other => panic!("should be refused: {other:?}"),
            }
        };
        assert!(refused(&|r| r.profiles[1].name = " ".to_owned()).contains("needs a name"));
        let twice = refused(&|r| r.profiles[1].name = "english ORIGINAL".to_owned());
        assert!(twice.contains("two profiles"), "{twice}");
        let bad = refused(&|r| {
            r.profiles[1].original_languages = vec![LanguageTag::canonical("German")];
        });
        assert!(
            bad.starts_with("Profile \"German original\": \"German\""),
            "{bad}"
        );
        let slot = refused(&|r| {
            r.profiles[2].audio[1].language = LanguageRef::Code(LanguageTag::canonical("und"));
        });
        assert!(slot.starts_with("Profile \"Other original\""), "{slot}");
        refused(&|r| r.language_corrections[0].language = LanguageTag::canonical("x"));
        let unknown = refused(&|r| r.profiles[0].preset = Some("french".to_owned()));
        assert!(unknown.contains("\"french\""), "{unknown}");
        refused(&|r| r.profiles[1].preset = Some("english".to_owned()));
    }

    #[test]
    fn the_check_tidies_word_lists() {
        let mut rules = RuleSet::default();
        rules.keywords.sdh = words(&[" SDH ", "cc", "sdh", "CC"]);
        rules.subtitle_duplicates.formats = vec![(" HDMV PGS ".to_owned(), " PGS ".to_owned())];
        rules.language_corrections[0].keywords = words(&["English", "english ", "eng"]);
        let rules = rules.checked().unwrap();
        assert_eq!(rules.keywords.sdh, ["SDH", "cc"]);
        assert_eq!(
            rules.subtitle_duplicates.formats,
            [("HDMV PGS".to_owned(), "PGS".to_owned())]
        );
        assert_eq!(rules.language_corrections[0].keywords, ["English", "eng"]);
        // The defaults have nothing to tidy.
        assert_eq!(RuleSet::default().checked().unwrap(), RuleSet::default());
    }

    #[test]
    fn the_check_keeps_one_default_slot_per_kind() {
        let mut rules = RuleSet::default();
        // English original: audio en (default), de; subtitles en Forced (default), de Forced, …
        rules.profiles[0].audio[1].default = true;
        rules.profiles[0].subtitles[2].default = true;
        rules.profiles[0].subtitles[6].default = true;
        // German original: no default subtitle slot at all.
        rules.profiles[1].subtitles[0].default = false;
        // Stored rules go through the same check when they are read.
        let stored: RuleSet =
            serde_json::from_str(&serde_json::to_string(&rules).unwrap()).unwrap();
        let subtitle_defaults = |p: &Profile| p.subtitles.iter().filter(|s| s.default).count();
        for rules in [rules.checked().unwrap(), stored.checked().unwrap()] {
            let english = &rules.profiles[0];
            assert!(english.audio[0].default && !english.audio[1].default);
            assert!(english.subtitles[0].default);
            assert_eq!(subtitle_defaults(english), 1);
            assert_eq!(subtitle_defaults(&rules.profiles[1]), 0);
        }
    }

    #[test]
    fn the_row_order_of_the_subtitle_formats_is_the_rank() {
        let duplicates = SubtitleDuplicates {
            dub_keywords: Vec::new(),
            formats: [
                ("SubRip/SRT", "SRT"),
                ("SubStationAlpha", "ASS"),
                ("HDMV PGS", "PGS"),
                ("ASS", "ass"),
            ]
            .into_iter()
            .map(|(c, f)| (c.to_owned(), f.to_owned()))
            .collect(),
        };
        assert_eq!(duplicates.rank("subrip/srt"), Some(0));
        assert_eq!(duplicates.rank("HDMV PGS"), Some(2));
        // Several codecs with one format: the topmost row counts.
        assert_eq!(duplicates.rank("ASS"), Some(1));
        assert_eq!(duplicates.rank("VobSub"), None);
        assert_eq!(duplicates.format_name("HDMV PGS"), "PGS");
        assert_eq!(duplicates.format_name("VobSub"), "VobSub");
    }

    #[test]
    fn stored_rules_from_before_d45_get_one_format_list() {
        // The old defaults: the rank put SRT, ASS, PGS, VobSub first; "SSA" had no codec.
        let mut old = serde_json::json!({ "subtitleDuplicates": {
            "dubKeywords": ["dubbed"],
            "formatPriority": ["PGS", "SRT", "SSA"],
            "formats": [["SubRip/SRT", "SRT"], ["SubStationAlpha", "ASS"], ["HDMV PGS", "PGS"], ["VobSub", "VobSub"]],
        }});
        migrate_stored(&mut old);
        assert_eq!(
            old,
            serde_json::json!({ "subtitleDuplicates": {
                "dubKeywords": ["dubbed"],
                "formats": [["HDMV PGS", "PGS"], ["SubRip/SRT", "SRT"], ["SubStationAlpha", "ASS"], ["VobSub", "VobSub"]],
            }})
        );
        // Current rules stay as they are.
        let current = serde_json::to_value(RuleSet::default()).unwrap();
        let mut again = current.clone();
        migrate_stored(&mut again);
        assert_eq!(again, current);
    }

    #[test]
    fn stored_codec_names_from_before_d92_are_split_by_kind() {
        let mut old = serde_json::to_value(RuleSet::default()).unwrap();
        let naming = old["naming"].as_object_mut().unwrap();
        naming.remove("videoCodecs");
        naming.remove("audioCodecs");
        naming.insert(
            "codecs".to_owned(),
            serde_json::json!([
                ["AC-3", "AC3"],
                ["HEVC/H.265/MPEG-H", "HEVC"],
                ["ALAC", "ALAC"],
                [" avc/h.264/mpeg-4p10 ", "H.264"],
            ]),
        );
        migrate_stored(&mut old);
        let naming = &old["naming"];
        assert_eq!(naming.get("codecs"), None);
        assert_eq!(
            naming["videoCodecs"],
            serde_json::json!([
                ["HEVC/H.265/MPEG-H", "HEVC"],
                [" avc/h.264/mpeg-4p10 ", "H.264"]
            ])
        );
        assert_eq!(
            naming["audioCodecs"],
            serde_json::json!([["AC-3", "AC3"], ["ALAC", "ALAC"]])
        );
        // Read and checked like saved rules: the stray spaces go, as they did before.
        let rules: RuleSet = serde_json::from_value(old.clone()).unwrap();
        let rules = rules.checked().unwrap();
        assert_eq!(
            rules.naming.video_codecs[1],
            ("avc/h.264/mpeg-4p10".to_owned(), "H.264".to_owned())
        );
        // A second run changes nothing.
        let mut again = old.clone();
        migrate_stored(&mut again);
        assert_eq!(again, old);
        // With the new lists present, a stray old one is dropped and they stay.
        let mut mixed = old.clone();
        mixed["naming"]["codecs"] = serde_json::json!([["VP9", "VP9"]]);
        migrate_stored(&mut mixed);
        assert_eq!(mixed, old);
    }

    #[test]
    fn codec_names_apply_to_their_kind_only() {
        let mut naming = RuleSet::default().naming;
        naming
            .video_codecs
            .push(("HEVC/H.265/MPEG-H".to_owned(), "HEVC".to_owned()));
        assert_eq!(
            naming.codec_label(TrackKind::Video, "hevc/h.265/mpeg-h"),
            "HEVC"
        );
        assert_eq!(naming.codec_label(TrackKind::Audio, "AC-3"), "AC3");
        // A name of one kind does not apply to the other.
        assert_eq!(naming.codec_label(TrackKind::Video, "AC-3"), "AC-3");
        assert_eq!(
            naming.codec_label(TrackKind::Audio, "HEVC/H.265/MPEG-H"),
            "HEVC/H.265/MPEG-H"
        );
        assert_eq!(naming.codec_label(TrackKind::Other, "AC-3"), "AC-3");
        assert_eq!(
            naming.codec_label(TrackKind::Subtitles, "SubRip/SRT"),
            "SubRip/SRT"
        );
    }

    #[test]
    fn the_check_refuses_rules_that_match_nothing() {
        let refused = |change: &dyn Fn(&mut RuleSet)| {
            let mut rules = RuleSet::default();
            change(&mut rules);
            match rules.checked() {
                Err(AppError::InvalidInput(message)) => message,
                other => panic!("should be refused: {other:?}"),
            }
        };
        let empty = refused(&|r| r.keywords.forced.push("  ".to_owned()));
        assert!(empty.starts_with("Forced keywords:"), "{empty}");
        let dub = refused(&|r| r.subtitle_duplicates.dub_keywords.push(String::new()));
        assert!(dub.starts_with("Words that remove a subtitle:"), "{dub}");
        let none = refused(&|r| r.language_corrections[1].keywords.clear());
        assert!(none.starts_with("Language correction 2 (de)"), "{none}");
        let code = refused(&|r| r.language_corrections[2].language = LanguageTag::canonical("x1"));
        assert!(code.starts_with("Language correction 3:"), "{code}");
        let code = refused(&|r| r.language_mappings[0].codes[0] = LanguageTag::canonical("Norsk"));
        assert!(code.starts_with("Same language 1:"), "{code}");
        let empty = refused(&|r| r.language_mappings[1].codes.clear());
        assert!(
            empty.starts_with("Same language 2 (he) has no code"),
            "{empty}"
        );
        let itself = refused(&|r| {
            r.language_mappings[1]
                .codes
                .push(LanguageTag::canonical("he"))
        });
        assert!(
            itself.starts_with("Same language 2 (he): he is the language itself"),
            "{itself}"
        );
        let twice = refused(&|r| {
            r.language_mappings[1]
                .codes
                .push(LanguageTag::canonical("nob"))
        });
        assert!(
            twice.starts_with("Same language 2 (he): nb is in row 1 too"),
            "{twice}"
        );
        let chain = refused(&|r| r.language_mappings[1].language = LanguageTag::canonical("nn"));
        assert!(
            chain.starts_with("Same language 2 (nn): nn itself counts as no"),
            "{chain}"
        );
        // The same code twice in a row is kept once, in its place.
        let mut rules = RuleSet::default();
        rules.language_mappings[0].codes = ["nb", "nob", "nn"]
            .into_iter()
            .map(LanguageTag::canonical)
            .collect();
        let codes = &rules.checked().unwrap().language_mappings[0].codes;
        assert_eq!(
            codes,
            &[LanguageTag::canonical("nb"), LanguageTag::canonical("nn")]
        );
        let profile = refused(&|r| {
            r.profiles[2].original_languages = vec![LanguageTag::canonical("nb")];
        });
        assert!(
            profile.starts_with("Profile \"Other original\": nb counts as no"),
            "{profile}"
        );
        let share = refused(&|r| r.forced_by_cues.max_percent = 101);
        assert!(share.contains("101 %"), "{share}");
        let half = refused(&|r| {
            r.subtitle_duplicates
                .formats
                .push(("VobSub".to_owned(), " ".to_owned()));
        });
        assert!(half.starts_with("Subtitle formats, row 5"), "{half}");
        let twice = refused(&|r| {
            r.subtitle_duplicates
                .formats
                .push(("vobsub".to_owned(), "VOB".to_owned()));
        });
        assert!(twice.contains("\"vobsub\" is listed twice"), "{twice}");
        // The switch turns the cue rule off (D140), so 0 % is refused and points there.
        let zero = refused(&|r| r.forced_by_cues.max_percent = 0);
        assert!(zero.contains("0 %") && zero.contains("switch"), "{zero}");
        for percent in [1, 100] {
            let mut rules = RuleSet::default();
            rules.forced_by_cues.max_percent = percent;
            assert!(rules.checked().is_ok());
        }
    }

    #[test]
    fn stored_same_language_rows_with_one_code_get_one_row_per_language() {
        let mut old = serde_json::json!({ "languageMappings": [
            { "from": "nb", "to": "no" },
            { "from": "iw", "to": "he" },
            { "from": "nn", "to": "no" },
        ]});
        migrate_stored(&mut old);
        let grouped = serde_json::json!({ "languageMappings": [
            { "language": "no", "codes": ["nb", "nn"] },
            { "language": "he", "codes": ["iw"] },
        ]});
        assert_eq!(old, grouped);
        let rules: RuleSet = serde_json::from_value(old.clone()).unwrap();
        assert_eq!(rules.checked().unwrap().language_mappings.len(), 2);
        // Rows in the current form stay as they are.
        migrate_stored(&mut old);
        assert_eq!(old, grouped);
    }

    #[test]
    fn a_cue_rule_off_by_zero_percent_becomes_the_switch_off() {
        let read = |mut stored: serde_json::Value| {
            migrate_stored(&mut stored);
            serde_json::from_value::<RuleSet>(stored)
                .unwrap()
                .checked()
                .unwrap()
                .forced_by_cues
        };
        // Before the switch (D140), 0 % turned the rule off: now off, with the default share.
        let off =
            read(serde_json::json!({ "forcedByCues": { "maxPercent": 0, "minReference": 150 } }));
        assert_eq!(
            off,
            ForcedByCues {
                enabled: false,
                max_percent: 20,
                min_reference: 150
            }
        );
        // Any other share was on and stays as it was.
        let on =
            read(serde_json::json!({ "forcedByCues": { "maxPercent": 30, "minReference": 100 } }));
        assert!(on.enabled && on.max_percent == 30, "{on:?}");
        // Switched off with a share stays off; a second run changes nothing.
        let stored = serde_json::json!({ "forcedByCues": { "enabled": false, "maxPercent": 30, "minReference": 100 } });
        let mut again = stored.clone();
        migrate_stored(&mut again);
        assert_eq!(again, stored);
    }

    #[test]
    fn templates_may_use_only_their_placeholders() {
        let refused = |change: &dyn Fn(&mut RuleSet)| {
            let mut rules = RuleSet::default();
            change(&mut rules);
            match rules.checked() {
                Err(AppError::InvalidInput(message)) => message,
                other => panic!("should be refused: {other:?}"),
            }
        };
        let typo = refused(&|r| r.naming.audio = "{language} {chanels}".to_owned());
        assert_eq!(
            typo,
            "Audio template: unknown placeholder {chanels}. Use {language}, {type}, {codec} or \
             {channels}."
        );
        let sub = refused(&|r| r.naming.subtitles.sdh = "SDH {codec}".to_owned());
        assert!(
            sub.starts_with(
                "SDH subtitle template: unknown placeholder {codec}. Use {language} or {format}."
            ),
            "{sub}"
        );
        let video = refused(&|r| r.naming.video = VideoNaming::Template("{type}".to_owned()));
        assert!(video.starts_with("Video template:"), "{video}");

        let mut rules = RuleSet::default();
        // Empty means "no name"; a lone brace is plain text; a known placeholder twice is fine.
        rules.naming.audio = String::new();
        rules.naming.subtitles.full = "Full {language} {language} {".to_owned();
        rules.naming.subtitles.forced = "Forced {language} ({format})".to_owned();
        rules.naming.video = VideoNaming::Template("Movie } {language}".to_owned());
        assert!(rules.checked().is_ok());
    }

    #[test]
    fn channel_and_codec_names_are_checked() {
        let refused = |change: &dyn Fn(&mut RuleSet)| {
            let mut rules = RuleSet::default();
            change(&mut rules);
            match rules.checked() {
                Err(AppError::InvalidInput(message)) => message,
                other => panic!("should be refused: {other:?}"),
            }
        };
        let zero = refused(&|r| r.naming.channels.push((0, "none".to_owned())));
        assert!(zero.starts_with("Channel names, row 10"), "{zero}");
        let empty = refused(&|r| r.naming.channels[0].1 = " ".to_owned());
        assert!(empty.starts_with("Channel names, row 1"), "{empty}");
        let twice = refused(&|r| r.naming.channels.push((6, "5.1 again".to_owned())));
        assert!(twice.contains("6 channels are listed twice"), "{twice}");
        let codec = refused(&|r| {
            r.naming
                .audio_codecs
                .push(("ac-3".to_owned(), "Dolby".to_owned()))
        });
        assert!(
            codec.starts_with("Audio codec names: the codec \"ac-3\""),
            "{codec}"
        );
        let half = refused(&|r| r.naming.audio_codecs.push((String::new(), "X".to_owned())));
        assert!(half.starts_with("Audio codec names, row 10"), "{half}");
        let video = refused(&|r| {
            r.naming.video_codecs.extend([
                ("VP9".to_owned(), "VP9".to_owned()),
                ("vp9".to_owned(), "Google VP9".to_owned()),
            ])
        });
        assert!(
            video.starts_with("Video codec names: the codec \"vp9\""),
            "{video}"
        );
        // The same codec in both lists is two rows of different kinds, not a duplicate.
        let mut both = RuleSet::default();
        both.naming
            .video_codecs
            .push(("AC-3".to_owned(), "odd".to_owned()));
        assert!(both.checked().is_ok());

        let mut rules = RuleSet::default();
        rules.naming.channels[0].1 = " Mono ".to_owned();
        rules.naming.audio_codecs[0] = (" AC-3 ".to_owned(), " DD ".to_owned());
        rules
            .naming
            .video_codecs
            .push((" AV1 ".to_owned(), " AV1 10-bit ".to_owned()));
        let rules = rules.checked().unwrap();
        assert_eq!(rules.naming.channels[0], (1, "Mono".to_owned()));
        assert_eq!(
            rules.naming.audio_codecs[0],
            ("AC-3".to_owned(), "DD".to_owned())
        );
        assert_eq!(
            rules.naming.video_codecs[0],
            ("AV1".to_owned(), "AV1 10-bit".to_owned())
        );
    }

    #[test]
    fn each_default_profile_has_its_own_preset() {
        let presets: Vec<_> = RuleSet::default()
            .profiles
            .into_iter()
            .map(|p| p.preset)
            .collect();
        assert_eq!(
            presets,
            [
                Some("english".to_owned()),
                Some("german".to_owned()),
                Some("other".to_owned())
            ]
        );
        // Profiles the user added have none, and rules saved without the field still load.
        let profile: Profile = serde_json::from_str(
            r#"{"name":"Mine","originalLanguages":[],"audio":[],"subtitles":[]}"#,
        )
        .unwrap();
        assert_eq!(profile.preset, None);
    }

    #[test]
    fn keywords_in_other_scripts() {
        assert!(contains_word("Español (Forced)", "forced"));
        assert!(!contains_word("überforced", "forced"));
    }

    #[test]
    fn naming_stored_before_d179_shows_regions_only_when_needed() {
        let mut stored = serde_json::to_value(RuleSet::default()).unwrap();
        let naming = stored["naming"].as_object_mut().unwrap();
        naming.remove("regionsOnlyWhenNeeded");
        naming.remove("regionsAlways");
        let rules = serde_json::from_value::<RuleSet>(stored)
            .unwrap()
            .checked()
            .unwrap();
        assert!(rules.naming.regions_only_when_needed);
        assert!(rules.naming.regions_always.is_empty());
    }

    #[test]
    fn regions_always_need_a_region_once_each() {
        let refused = |change: &dyn Fn(&mut RuleSet)| {
            let mut rules = RuleSet::default();
            change(&mut rules);
            match rules.checked() {
                Err(AppError::InvalidInput(message)) => message,
                other => panic!("should be refused: {other:?}"),
            }
        };
        let no_region = refused(&|r| r.naming.regions_always = vec![LanguageTag::canonical("pt")]);
        assert!(no_region.contains("has no region"), "{no_region}");
        let twice = refused(&|r| {
            r.naming.regions_always = vec![
                LanguageTag::canonical("pt-BR"),
                LanguageTag::canonical("pt-br"),
            ];
        });
        assert!(twice.contains("listed twice"), "{twice}");
        let word = refused(&|r| r.naming.regions_always = vec![LanguageTag::canonical("Brazil")]);
        assert!(word.starts_with("Always show the region for"), "{word}");

        let mut rules = RuleSet::default();
        rules.naming.regions_always = vec![LanguageTag::canonical("es_419")];
        let rules = rules.checked().unwrap();
        assert_eq!(rules.naming.regions_always[0].as_str(), "es-419");
    }

    #[test]
    fn a_region_shows_when_needed_listed_or_switched_on() {
        let tag = |s: &str| LanguageTag::parse(s).unwrap();
        let mut naming = RuleSet::default().naming;
        assert!(!naming.shows_region(&tag("en-US"), false));
        assert!(naming.shows_region(&tag("en-US"), true));
        naming.regions_always = vec![tag("pt-BR")];
        assert!(naming.shows_region(&tag("pt-BR"), false));
        assert!(!naming.shows_region(&tag("pt-PT"), false));
        naming.regions_always.clear();
        naming.regions_only_when_needed = false;
        assert!(naming.shows_region(&tag("en-US"), false));
    }
}
