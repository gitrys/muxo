import type {
  AudioCondition,
  AudioSlot_Serialize,
  ConditionKind,
  ConditionLanguage,
  LanguageRef,
  Profile_Serialize,
  RuleSet_Serialize,
  SubtitleCondition,
  SubtitleKind,
  SubtitleSlot_Serialize,
  VideoNaming,
} from "@/bindings";

/**
 * Small, pure changes to the rules the user edits (MVP 3d). The backend checks the whole rule set
 * when it is saved (codes, names); these only keep lists in shape.
 */

export const SUBTITLE_KINDS: { value: SubtitleKind; label: string }[] = [
  { value: "forced", label: "Forced" },
  { value: "full", label: "Full" },
  { value: "sdh", label: "SDH" },
  { value: "commentary", label: "Commentary" },
];

/** The kinds a subtitle condition can name (D137); `short` for the chips. */
export const CONDITION_KINDS: { value: ConditionKind; label: string; short: string }[] = [
  { value: "fullOrSdh", label: "Full or SDH", short: "Full/SDH" },
  { value: "full", label: "Full", short: "Full" },
  { value: "sdh", label: "SDH", short: "SDH" },
  { value: "forced", label: "Forced", short: "Forced" },
  { value: "commentary", label: "Commentary", short: "Commentary" },
];

/** "Only without Full" of D129 as a condition: no Full subtitle in the slot's own language. */
export const NO_FULL_IN_SLOT_LANGUAGE: SubtitleCondition = { language: "slot", kind: "full" };

export function newAudioCondition(): AudioCondition {
  return { language: { code: "" } };
}

export function newSubtitleCondition(): SubtitleCondition {
  return { language: { code: "" }, kind: "fullOrSdh" };
}

/** The code of a condition's language; `null` for "same language" and "original language". */
export function conditionCodeOf(language: ConditionLanguage): string | null {
  return typeof language === "object" ? language.code : null;
}

/**
 * A condition in a few words for its chip in the slot row: "no de", "no en Full", "no de Full/SDH".
 * "Same language" shows the slot's code ("same" while the slot takes the original language).
 */
export function conditionText(
  condition: AudioCondition | SubtitleCondition,
  slotLanguage: LanguageRef,
): string {
  const { language } = condition;
  const code =
    language === "slot"
      ? (codeOf(slotLanguage) ?? "original")
      : language === "original"
        ? "original"
        : language.code.trim() || "?";
  const kind = "kind" in condition ? CONDITION_KINDS.find((k) => k.value === condition.kind)?.short : undefined;
  return kind ? `no ${code} ${kind}` : `no ${code}`;
}

/** The list with the item at `index` moved by `delta` places; unchanged at the edges. */
export function moveItem<T>(list: readonly T[], index: number, delta: -1 | 1): T[] {
  const to = index + delta;
  if (index < 0 || index >= list.length || to < 0 || to >= list.length) return [...list];
  const next = [...list];
  [next[index], next[to]] = [next[to], next[index]];
  return next;
}

export function removeAt<T>(list: readonly T[], index: number): T[] {
  return list.filter((_, i) => i !== index);
}

export function replaceAt<T>(list: readonly T[], index: number, item: T): T[] {
  return list.map((old, i) => (i === index ? item : old));
}

/** True if the profile is folded: its name is in `folded`, ignoring case and outer spaces. */
export function isFolded(folded: readonly string[], name: string): boolean {
  const key = name.trim().toLowerCase();
  return key !== "" && folded.some((n) => n.toLowerCase() === key);
}

/**
 * The folded names once `name` is folded (`fold`) or opened: only names of `profiles`, so the
 * names of removed or renamed profiles drop out on the way.
 */
export function foldedAfter(
  folded: readonly string[],
  profiles: readonly { name: string }[],
  name: string,
  fold: boolean,
): string[] {
  const target = name.trim().toLowerCase();
  return profiles
    .map((p) => p.name.trim())
    .filter((n) => n !== "" && (n.toLowerCase() === target ? fold : isFolded(folded, n)));
}

/** The folded names after a folded profile was renamed from `from` to `to`, so it stays folded. */
export function foldedRenamed(folded: readonly string[], from: string, to: string): string[] {
  if (!isFolded(folded, from)) return [...folded];
  const key = from.trim().toLowerCase();
  const rest = folded.filter((n) => n.toLowerCase() !== key);
  return to.trim() === "" ? rest : [...rest, to.trim()];
}

function languageOf(language: LanguageRef): string {
  return codeOf(language) || "Original";
}

/**
 * One line for a folded profile: its languages, the audio slots and the subtitle slots, the
 * default slot of each and the switched-off ones (D139) marked
 * ("en · Audio: en (default), de (off) · 7 subtitle slots (1 off), default en Forced").
 */
export function profileSummary(profile: Profile_Serialize): string {
  const languages = profile.originalLanguages.length === 0 ? "All other languages" : profile.originalLanguages.join(", ");
  const audio =
    profile.audio.length === 0
      ? "No audio slot"
      : `Audio: ${profile.audio
          .map((s) => `${languageOf(s.language)}${s.default ? " (default)" : ""}${s.enabled ? "" : " (off)"}`)
          .join(", ")}`;
  const count = profile.subtitles.length;
  const off = profile.subtitles.filter((s) => !s.enabled).length;
  const subtitleDefault = profile.subtitles.find((s) => s.default);
  const kind = SUBTITLE_KINDS.find((k) => k.value === subtitleDefault?.kind)?.label ?? "";
  const subtitles =
    `${count === 0 ? "No" : count} subtitle slot${count === 1 ? "" : "s"}` +
    (off > 0 ? ` (${off} off)` : "") +
    (subtitleDefault ? `, default ${languageOf(subtitleDefault.language)} ${kind}` : "");
  return [languages, audio, subtitles].join(" · ");
}

/**
 * The slots with the Default box of `index` set to `on`: one default slot per kind in a profile, so
 * setting it clears the others (as the backend's check keeps only the first).
 */
export function withDefaultSlot<T extends { default: boolean }>(slots: readonly T[], index: number, on: boolean): T[] {
  return slots.map((slot, i) => {
    const next = i === index ? on : on ? false : slot.default;
    return next === slot.default ? slot : { ...slot, default: next };
  });
}

/** The slot switched on or off (D139); switched off, it is no longer the Default slot. */
export function withSlotEnabled<T extends { default: boolean; enabled: boolean }>(slot: T, enabled: boolean): T {
  return { ...slot, enabled, default: enabled && slot.default };
}

/**
 * The list with the entries of `input` added: split at commas, trimmed, empty parts skipped, and
 * entries already listed (ignoring case) skipped.
 */
export function addWords(list: readonly string[], input: string): string[] {
  const next = [...list];
  for (const part of input.split(",")) {
    const word = part.trim();
    if (word !== "" && !next.some((w) => w.toLowerCase() === word.toLowerCase())) next.push(word);
  }
  return next;
}

/**
 * Formats on more than one row of the subtitle formats (D45, gitrys/muxo#26), with their row
 * numbers (from 1): the rank of the first row counts for all. Ignoring case and empty formats.
 */
export function sharedFormats(rows: readonly [string, string][]): { format: string; rows: number[] }[] {
  const byFormat = new Map<string, { format: string; rows: number[] }>();
  rows.forEach(([, format], index) => {
    const name = format.trim();
    if (name === "") return;
    const entry = byFormat.get(name.toLowerCase()) ?? { format: name, rows: [] };
    entry.rows.push(index + 1);
    byFormat.set(name.toLowerCase(), entry);
  });
  return [...byFormat.values()].filter((entry) => entry.rows.length > 1);
}

/** "New profile", or "New profile 2", 3, … when the name is taken (names compare ignoring case). */
export function newProfileName(profiles: readonly Profile_Serialize[]): string {
  const taken = new Set(profiles.map((p) => p.name.trim().toLowerCase()));
  if (!taken.has("new profile")) return "New profile";
  let n = 2;
  while (taken.has(`new profile ${n}`)) n += 1;
  return `New profile ${n}`;
}

/** A new profile: the original language's audio first and as default, nothing else yet. */
export function newProfile(profiles: readonly Profile_Serialize[]): Profile_Serialize {
  return {
    name: newProfileName(profiles),
    preset: null,
    originalLanguages: [],
    audio: [{ language: "original", default: true, conditions: [], enabled: true, bestOnly: false }],
    subtitles: [],
  };
}

export function newAudioSlot(): AudioSlot_Serialize {
  return { language: "original", default: false, conditions: [], enabled: true, bestOnly: false };
}

export function newSubtitleSlot(): SubtitleSlot_Serialize {
  return {
    language: "original",
    kind: "full",
    default: false,
    conditions: [],
    enabled: true,
  };
}

/**
 * The slot with another kind. Switched to SDH, it gets "no Full in the same language" (D129,
 * D137) unless it has that already, as in the default profiles; other conditions stay, also when
 * the slot leaves SDH (they show as chips in its row).
 */
export function withSubtitleKind(slot: SubtitleSlot_Serialize, kind: SubtitleKind): SubtitleSlot_Serialize {
  const hasNoFull = slot.conditions.some(
    (c) => c.language === NO_FULL_IN_SLOT_LANGUAGE.language && c.kind === NO_FULL_IN_SLOT_LANGUAGE.kind,
  );
  const conditions =
    kind === "sdh" && slot.kind !== "sdh" && !hasNoFull ? [...slot.conditions, NO_FULL_IN_SLOT_LANGUAGE] : slot.conditions;
  return { ...slot, kind, conditions };
}

/** The code of a slot's language; `null` for "the original language". */
export function codeOf(language: LanguageRef): string | null {
  return language === "original" ? null : language.code;
}

/** True if some profile names no languages, so it applies to all other files. */
export function hasFallback(rules: RuleSet_Serialize): boolean {
  return rules.profiles.some((p) => p.originalLanguages.length === 0);
}

/** True if the draft differs from the saved rules. */
export function isChanged(draft: RuleSet_Serialize, saved: RuleSet_Serialize): boolean {
  return JSON.stringify(draft) !== JSON.stringify(saved);
}

/** The default version of a profile, found by its `preset` (so also after a rename); `null` for
 * a profile the user added or while the defaults are not loaded. */
export function defaultOf(
  profile: Profile_Serialize,
  defaults: RuleSet_Serialize | null,
): Profile_Serialize | null {
  if (profile.preset === null || defaults === null) return null;
  return defaults.profiles.find((p) => p.preset === profile.preset) ?? null;
}

/** True if the profile has a default version and differs from it. */
export function differsFromDefault(profile: Profile_Serialize, defaults: RuleSet_Serialize | null): boolean {
  const original = defaultOf(profile, defaults);
  return original !== null && JSON.stringify(original) !== JSON.stringify(profile);
}

/** The pages of Settings > Rules, each with the part of the rules it edits. */
export type RulePage = "profiles" | "subtitle-kinds" | "language-correction" | "duplicates" | "track-names";

export const RULE_PAGES: { id: RulePage; title: string; description: string }[] = [
  {
    id: "profiles",
    title: "Profiles",
    description:
      "Which audio and subtitle tracks to keep, in which order, by the original language of the file. The first profile that names the original language applies, otherwise the first one without languages.",
  },
  {
    id: "subtitle-kinds",
    title: "Subtitle kinds",
    description:
      "How Muxo tells forced, SDH and commentary subtitles from full ones when the file sets no flag: by words in the title, then by the number of cues.",
  },
  {
    id: "language-correction",
    title: "Language correction",
    description:
      "Languages for audio and subtitle tracks the file gives none, taken from words in the track title, and language codes that count as another, such as nb as no.",
  },
  {
    id: "duplicates",
    title: "Duplicates and dubs",
    description:
      "Tracks the rules remove besides those no slot takes: subtitles with certain words in the title, the same subtitle in a worse format, and with Best only the same sound in a worse audio format.",
  },
  {
    id: "track-names",
    title: "Track names",
    description:
      "The names the rules give tracks: the video title, templates for audio and subtitles, and the names of channel counts and codecs in them.",
  },
];

/** The part of the rules a page edits. */
export function partOf(page: RulePage, rules: RuleSet_Serialize): unknown {
  switch (page) {
    case "profiles":
      return { profiles: rules.profiles, unlisted: rules.unlisted };
    case "subtitle-kinds":
      return { keywords: rules.keywords, forcedByCues: rules.forcedByCues };
    case "language-correction":
      return { languageCorrections: rules.languageCorrections, languageMappings: rules.languageMappings };
    case "duplicates":
      return { subtitleDuplicates: rules.subtitleDuplicates, audioFormats: rules.audioFormats };
    case "track-names":
      return rules.naming;
  }
}

/**
 * True if two parts of the rules are equal. Both come from the backend in the same field order
 * and the editor only replaces values, so comparing their JSON is enough.
 */
export function samePart(a: unknown, b: unknown): boolean {
  return JSON.stringify(a) === JSON.stringify(b);
}

/** True if the draft differs from the saved rules on this page (unsaved changes there). */
export function pageChanged(page: RulePage, draft: RuleSet_Serialize, saved: RuleSet_Serialize): boolean {
  return !samePart(partOf(page, draft), partOf(page, saved));
}

/** A number typed into a field: digits only (others are dropped), `null` while empty. */
export function digitsOf(input: string): number | null {
  const digits = input.replace(/\D/g, "");
  return digits === "" ? null : Number(digits);
}

/** How the video track is named, as one word for the segmented control. */
export type VideoChoice = "fileName" | "template" | "keep";

export function videoChoiceOf(video: VideoNaming): VideoChoice {
  return typeof video === "string" ? video : "template";
}

/** The next free channel count for a new row of the channel names (one more than the largest). */
export function nextChannelCount(channels: readonly [number, string][]): number {
  return channels.reduce((max, [count]) => Math.max(max, count), 0) + 1;
}
