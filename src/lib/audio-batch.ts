/**
 * The list of Audio sync (D150): several references and the files whose tracks are added to them,
 * paired by episode, each pair with the state the single view had for its one pair. Pure parts;
 * the tab holds the pairs and asks the backend to pair new files (`pair_audio_files`).
 */
import type {
  AlignResult_Serialize,
  FilePair_Serialize,
  Job_Serialize,
  MergeTarget,
  NewFileFolder,
  PitchMode,
  SpeedChange_Deserialize,
  SpeechSource,
  StretchFormat,
  Track_Serialize,
} from "@/bindings";
import {
  alignResultOf,
  channelsLabel,
  defaultsFor,
  jobPhase,
  parseOffset,
  preferredTrack,
  replaceBlocker,
  resultSummary,
  speechFor,
  speechOptions,
  speechSources,
  speedOf,
  speedWords,
  stretchable,
  writeBlocker,
  type JobPhase,
  type Slot,
  type SpeechChoice,
  type SpeechOption,
} from "@/lib/audio-sync";
import { fitLine, type Marking, type View } from "@/lib/audio-view";
import { languageLabel } from "@/lib/language-dialog";

/** What the single view keeps for one pair: as typed, chosen and started there. */
export type PairState = {
  referenceChoice: { path: string; id: number } | null;
  otherChoice: { path: string; id: number } | null;
  /** The track of the other file to add, when not the measured one (D156): a track, or the measured
   * one on purpose; `null` follows the choice for all episodes. Counts only for its file. */
  addChoice: { path: string; id: number | "measured" } | null;
  /** The measurement started, and the files and tracks it is for. */
  align: { id: number; key: string } | null;
  alignError: string | null;
  merge: { id: number; target: MergeTarget } | null;
  mergeError: string | null;
  /** As typed; `edited` once changed by hand, so a measurement no longer fills it. */
  offset: { text: string; edited: boolean };
  /** Language and name as typed, for the track they were typed for. */
  fields: { key: string; language: string; name: string } | null;
  /** Where the waveforms look, for the measurement it was set for (D143). */
  viewState: { id: number; view: View } | null;
  /** The subtitles that tell where someone speaks, per file (D144). */
  speechChoice: Record<Slot, SpeechChoice | null>;
  /** What the mouse set in the waves, for the measurement it was set in (D145). */
  markingState: (Marking & { seq: number }) | null;
  /** Ticked for "Add tracks to N files" (D151); `null`: as the measurement suggests. */
  checked: boolean | null;
  /** A track at another speed is added only moved, not stretched (D174). */
  stretchOff: boolean;
};

export const FRESH_STATE: PairState = {
  referenceChoice: null,
  otherChoice: null,
  addChoice: null,
  align: null,
  alignError: null,
  merge: null,
  mergeError: null,
  offset: { text: "0", edited: false },
  fields: null,
  viewState: null,
  speechChoice: { reference: null, other: null },
  markingState: null,
  checked: null,
  stretchOff: false,
};

/**
 * What was typed, ticked and written for the two files of a row; it says nothing about others. The
 * rest of the state names its file or measurement itself.
 */
const FILES_STATE = {
  merge: FRESH_STATE.merge,
  mergeError: FRESH_STATE.mergeError,
  offset: FRESH_STATE.offset,
  checked: FRESH_STATE.checked,
  stretchOff: FRESH_STATE.stretchOff,
} satisfies Partial<PairState>;

/** A row of the list. `id` stays while files are added or chosen, so its state stays with it. */
export type Pair = {
  id: number;
  reference: string | null;
  other: string | null;
  /** `S01E02` as the backend found it; `null` without one. */
  code: string | null;
  state: PairState;
};

/**
 * The state `pair` keeps with these files (D150 addendum): another file in place of one, or one taken out,
 * drops the offset, the tick and "Written" of the old ones. Filling an empty side keeps them, as
 * the offset may be typed before the files are chosen.
 */
function stateFor(pair: Pair, files: Pick<Pair, Slot>): PairState {
  const left = (slot: Slot) => pair[slot] !== null && pair[slot] !== files[slot];
  return left("reference") || left("other") ? { ...pair.state, ...FILES_STATE } : pair.state;
}

export function hasFiles(pair: Pair): boolean {
  return pair.reference !== null || pair.other !== null;
}

function complete(pair: Pair): boolean {
  return pair.reference !== null && pair.other !== null;
}

/** The group dropped or chosen files go to: the one with fewer files, the references when even. */
export function dropGroup(pairs: readonly Pair[]): Slot {
  const references = pairs.filter((p) => p.reference !== null).length;
  const others = pairs.filter((p) => p.other !== null).length;
  return references <= others ? "reference" : "other";
}

/**
 * What the backend pairs when `paths` are added to `slot`: the files of the pairs that miss a
 * partner and the new ones (a file already in the group is not added twice). Two files dropped
 * into an empty tab are a reference and its track to add, as before the list (D142).
 */
export function pairingInput(
  pairs: readonly Pair[],
  slot: Slot,
  paths: readonly string[],
): { references: string[]; others: string[] } {
  const open = pairs.filter((p) => !complete(p));
  const references = open.flatMap((p) => (p.reference === null ? [] : [p.reference]));
  const others = open.flatMap((p) => (p.other === null ? [] : [p.other]));
  if (!pairs.some(hasFiles) && paths.length === 2) return { references: [paths[0]], others: [paths[1]] };
  const known = new Set(pairs.flatMap((p) => (slot === "reference" ? p.reference : p.other) ?? []));
  const fresh = [...new Set(paths)].filter((path) => !known.has(path));
  return slot === "reference"
    ? { references: [...references, ...fresh], others }
    : { references, others: [...others, ...fresh] };
}

const collator = new Intl.Collator(undefined, { numeric: true, sensitivity: "base" });

/** Episodes in order, rows without one after them by name. */
function rowOrder(a: Pair, b: Pair): number {
  if (a.code !== null && b.code !== null) return collator.compare(a.code, b.code) || a.id - b.id;
  if (a.code !== null) return -1;
  if (b.code !== null) return 1;
  return collator.compare(nameOf(a), nameOf(b)) || a.id - b.id;
}

function nameOf(pair: Pair): string {
  return fileName(pair.reference ?? pair.other ?? "");
}

/** The last part of a path, `/` or `\` before it. */
export function fileName(path: string): string {
  return path.slice(Math.max(path.lastIndexOf("/"), path.lastIndexOf("\\")) + 1);
}

/**
 * The pairs after the backend paired `input` (from [`pairingInput`]): complete pairs stay as they
 * are; the open ones become the new rows. A row keeps the id and state (`stateFor`) of the open pair that had
 * its reference, else of the one that had its other file, else of a pair without files.
 */
export function withPairing(
  pairs: readonly Pair[],
  input: { references: string[]; others: string[] },
  answer: readonly FilePair_Serialize[],
  newId: () => number,
): Pair[] {
  const kept = pairs.filter(complete);
  const open = pairs.filter((p) => !complete(p));
  const used = new Set<number>();
  const take = (found: Pair | undefined) => {
    if (found === undefined || used.has(found.id)) return undefined;
    used.add(found.id);
    return found;
  };
  const rows = answer.map((row): Pair => {
    const reference = row.reference == null ? null : (input.references[row.reference] ?? null);
    const other = row.other == null ? null : (input.others[row.other] ?? null);
    const before =
      take(reference === null ? undefined : open.find((p) => p.reference === reference)) ??
      take(other === null ? undefined : open.find((p) => p.other === other)) ??
      take(open.find((p) => !hasFiles(p) && !used.has(p.id)));
    const state = before === undefined ? FRESH_STATE : stateFor(before, { reference, other });
    return { id: before?.id ?? newId(), reference, other, code: row.code ?? null, state };
  });
  const all = [...kept, ...rows];
  // Nothing to show: the single view's pair stays, with what was typed into it.
  const empty = open.find((p) => !hasFiles(p));
  if (all.length === 0 && empty !== undefined) return [empty];
  return orEmpty(all.sort(rowOrder), newId);
}

/** A pair without files, for the single view before anything is chosen. */
export function emptyPair(id: number): Pair {
  return { id, reference: null, other: null, code: null, state: FRESH_STATE };
}

/** There is always a pair: the single view types into it before files are chosen. */
function orEmpty(pairs: Pair[], newId: () => number): Pair[] {
  return pairs.length > 0 ? pairs : [emptyPair(newId())];
}

function withSlot(pair: Pair, slot: Slot, path: string | null): Pair {
  const files = { reference: pair.reference, other: pair.other, [slot]: path };
  return { ...pair, ...files, state: stateFor(pair, files) };
}

/** The pairs without the files of `slot`; rows left without files go. */
export function withoutGroup(pairs: readonly Pair[], slot: Slot, newId: () => number): Pair[] {
  return orEmpty(
    pairs.map((p) => withSlot(p, slot, null)).filter(hasFiles),
    newId,
  );
}

/** The file chosen for `slot` of the row `id` (the single view's "Choose…"); see `stateFor` for what stays. */
export function withFile(pairs: readonly Pair[], id: number, slot: Slot, path: string): Pair[] {
  return pairs.map((p) => (p.id === id ? withSlot(p, slot, path) : p));
}

/** The row `step` before or after `id`, or `null` at either end. */
export function neighbour(pairs: readonly Pair[], id: number, step: 1 | -1): number | null {
  const at = pairs.findIndex((p) => p.id === id);
  if (at < 0) return null;
  return pairs[at + step]?.id ?? null;
}

/** The tracks of one file as read, or being read. */
export type TrackLoad = { loading: boolean; tracks: Track_Serialize[] | null; error: string | null };

/** The language, codec, channels and flags that make two audio tracks of different files "the same" (D152). */
export function trackKind(track: Track_Serialize): string {
  const language = track.languageIetf ?? track.language ?? "";
  return JSON.stringify([language, track.codec, track.channels, track.flags.commentary, track.flags.visualImpaired]);
}

/** "German · AC-3 · 5.1 · commentary". */
export function kindLabel(track: Track_Serialize, names: ReadonlyMap<string, string>): string {
  const code = track.languageIetf ?? track.language;
  return [
    code === null ? "Unknown language" : languageLabel(names, code),
    track.codec,
    channelsLabel(track.channels),
    track.flags.commentary ? "commentary" : null,
    track.flags.visualImpaired ? "audio description" : null,
  ]
    .filter((part) => part !== null && part !== "")
    .join(" · ");
}

export type TrackKindOption = { key: string; label: string; files: number };

/**
 * The kinds of audio track the files of one side have, the most common first: what "Measure with"
 * offers for all rows (D152). `files`: how many of the files read have one.
 */
export function kindsOf(trackLists: readonly (readonly Track_Serialize[] | null)[], names: ReadonlyMap<string, string>): TrackKindOption[] {
  const found = new Map<string, TrackKindOption>();
  for (const tracks of trackLists) {
    if (tracks === null) continue;
    const seen = new Set<string>();
    for (const track of tracks) {
      if (track.kind !== "audio") continue;
      const key = trackKind(track);
      if (seen.has(key)) continue;
      seen.add(key);
      const before = found.get(key);
      found.set(key, { key, label: before?.label ?? kindLabel(track, names), files: (before?.files ?? 0) + 1 });
    }
  }
  return [...found.values()].sort((a, b) => b.files - a.files || a.label.localeCompare(b.label));
}

/** The track a row takes for one file, and why: chosen for the episode, of the kind chosen for all, or the default. */
export type TrackUse = { id: number | null; own: boolean; kindMissing: boolean };

/**
 * The track in use for `path` (D152): the one chosen in the episode while the file has it, else
 * the first of the kind chosen for all, else the default track (`preferredTrack`).
 */
export function trackUse(
  tracks: readonly Track_Serialize[] | null,
  choice: { path: string; id: number } | null,
  path: string | null,
  kind: string | null,
): TrackUse {
  if (tracks === null) return { id: null, own: false, kindMissing: false };
  const audio = tracks.filter((t) => t.kind === "audio");
  if (choice !== null && choice.path === path && audio.some((t) => t.id === choice.id)) {
    return { id: choice.id, own: true, kindMissing: false };
  }
  if (kind !== null) {
    const found = audio.find((t) => trackKind(t) === kind);
    if (found !== undefined) return { id: found.id, own: false, kindMissing: false };
    return { id: preferredTrack(tracks), own: false, kindMissing: true };
  }
  return { id: preferredTrack(tracks), own: false, kindMissing: false };
}

/**
 * The track of the other file a row adds (D156): the one chosen in the episode while the file has
 * it (or the measured one, chosen so), else the first of the kind chosen for all, else the measured
 * one. A kind the file lacks gives the measured one with `kindMissing`, so no other track is added.
 */
export function addUse(
  tracks: readonly Track_Serialize[] | null,
  choice: { path: string; id: number | "measured" } | null,
  path: string | null,
  kind: string | null,
  measured: number | null,
): TrackUse {
  if (tracks === null || measured === null) return { id: null, own: false, kindMissing: false };
  const audio = tracks.filter((t) => t.kind === "audio");
  if (choice !== null && choice.path === path) {
    if (choice.id === "measured") return { id: measured, own: true, kindMissing: false };
    const chosen = choice.id;
    if (audio.some((t) => t.id === chosen)) return { id: chosen, own: true, kindMissing: false };
  }
  if (kind !== null) {
    const found = audio.find((t) => trackKind(t) === kind);
    if (found !== undefined) return { id: found.id, own: false, kindMissing: false };
    return { id: measured, own: false, kindMissing: true };
  }
  return { id: measured, own: false, kindMissing: false };
}

/**
 * What is chosen in the list for all rows: language and name (D151), the kind of track per side to
 * measure with (D152), and the kind of track to add (D156; `null`: the measured one).
 */
export type Shared = {
  language: string;
  name: string;
  referenceKind: string | null;
  otherKind: string | null;
  addKind: string | null;
  /** How a track at another speed is stretched and encoded (D174), in the list and every episode. */
  pitch: PitchMode;
  format: StretchFormat;
};

export const NOTHING_SHARED: Shared = {
  language: "",
  name: "",
  referenceKind: null,
  otherKind: null,
  addKind: null,
  pitch: "resample",
  format: "flac",
};

/** What follows from a pair's state, the tracks of its files and the jobs: the same for its row and the single view. */
export type PairFacts = {
  reference: TrackLoad;
  other: TrackLoad;
  referenceTrack: number | null;
  otherTrack: number | null;
  /** How the track of each file was chosen (D152). */
  referenceUse: TrackUse;
  otherUse: TrackUse;
  /** The track of the other file that is added (D156): the measured one unless another is chosen. */
  addTrack: number | null;
  addUse: TrackUse;
  speechTracks: Record<Slot, SpeechOption[]>;
  speechNow: Record<Slot, SpeechChoice | null>;
  sources: Record<Slot, SpeechSource[]>;
  /** The files and tracks a measurement counts for; `null` until both are known. */
  alignKey: string | null;
  /** The measurement started last, whatever it was for (to cancel it). */
  anyAlignJob: Job_Serialize | undefined;
  alignPhase: JobPhase | null;
  result: AlignResult_Serialize | null;
  /** The measured offset when it can be taken over as it is (with another speed: while stretched). */
  measured: number | null;
  /** A track at another speed is stretched when added (D174); does not count for a constant offset. */
  stretching: boolean;
  /** The stretch "Add track" asks for; `null` for a constant offset or when not stretched. */
  speed: SpeedChange_Deserialize | null;
  offsetShown: string;
  offsetMs: number | null;
  mergeJob: Job_Serialize | undefined;
  mergePhase: JobPhase | null;
  /** The offset was measured and taken over, or typed by hand: not the "0" a row starts with. */
  offsetChosen: boolean;
  /** Its track was added. */
  written: boolean;
  /** Language and name typed count for this file and the track added. */
  otherKey: string;
  language: string;
  name: string;
};

export function factsOf(
  pair: Pair,
  tracksOf: (path: string | null) => TrackLoad,
  jobOf: (id: number | null) => Job_Serialize | undefined,
  names: ReadonlyMap<string, string>,
  /** Chosen in the list for all rows (D151, D152); empty or `null`: each track's own, the default track. */
  shared: Shared,
): PairFacts {
  const s = pair.state;
  const reference = tracksOf(pair.reference);
  const other = tracksOf(pair.other);
  const referenceUse = trackUse(reference.tracks, s.referenceChoice, pair.reference, shared.referenceKind);
  const otherUse = trackUse(other.tracks, s.otherChoice, pair.other, shared.otherKind);
  const referenceTrack = referenceUse.id;
  const otherTrack = otherUse.id;
  const addTracking = addUse(other.tracks, s.addChoice, pair.other, shared.addKind, otherTrack);
  const addTrack = addTracking.id;
  const speechTracks = {
    reference: reference.tracks === null ? [] : speechOptions(reference.tracks, names),
    other: other.tracks === null ? [] : speechOptions(other.tracks, names),
  };
  const speechNow = {
    reference: speechFor(s.speechChoice.reference, pair.reference),
    other: speechFor(s.speechChoice.other, pair.other),
  };
  const sources = {
    reference: speechSources(speechNow.reference, speechTracks.reference),
    other: speechSources(speechNow.other, speechTracks.other),
  };
  const alignKey =
    pair.reference !== null && referenceTrack !== null && pair.other !== null && otherTrack !== null
      ? JSON.stringify([pair.reference, referenceTrack, pair.other, otherTrack])
      : null;
  const anyAlignJob = jobOf(s.align?.id ?? null);
  const current = s.align !== null && s.align.key === alignKey;
  const alignJob = current ? anyAlignJob : undefined;
  const alignPhase = current ? jobPhase(alignJob, "Measuring") : null;
  const result = alignResultOf(alignJob);
  const stretching = !s.stretchOff;
  const measured = result !== null && resultSummary(result, stretching).adopt ? result.offsetMs : null;
  const offsetShown = !s.offset.edited && measured !== null ? String(measured) : s.offset.text;
  const mergeJob = jobOf(s.merge?.id ?? null);
  const otherKey = pair.other !== null && addTrack !== null ? JSON.stringify([pair.other, addTrack]) : "";
  const defaults = defaultsFor(other.tracks?.find((t) => t.id === addTrack));
  const typed = s.fields?.key === otherKey ? s.fields : null;
  const mergePhase = s.merge === null ? null : jobPhase(mergeJob, "Adding the track");
  const sharedOr = (value: string, own: string) => (value.trim() === "" ? own : value);
  return {
    reference,
    other,
    referenceTrack,
    otherTrack,
    referenceUse,
    otherUse,
    addTrack,
    addUse: addTracking,
    speechTracks,
    speechNow,
    sources,
    alignKey,
    anyAlignJob,
    alignPhase,
    result,
    measured,
    stretching,
    speed: speedOf(result, stretching, shared.pitch, shared.format),
    offsetShown,
    offsetMs: parseOffset(offsetShown),
    offsetChosen: s.offset.edited || measured !== null,
    written: mergePhase?.phase === "succeeded",
    mergeJob,
    mergePhase,
    otherKey,
    // Typed in the episode, else typed in the list, else the track's own.
    language: typed?.language ?? sharedOr(shared.language, defaults.language),
    name: typed?.name ?? sharedOr(shared.name, defaults.name),
  };
}

/** Whether "Measure all" measures the pair: both tracks known, nothing measured for them, nothing running. */
export function wantsMeasuring(facts: PairFacts): boolean {
  if (facts.alignKey === null || facts.mergePhase?.phase === "running") return false;
  return facts.alignPhase === null || facts.alignPhase.phase === "ended";
}

/** Whether the pair's measurement waits or runs (for "Stop"). */
export function measuringNow(facts: PairFacts): boolean {
  const state = facts.anyAlignJob?.state;
  return state === "queued" || state === "running";
}

/** Whether the pair's track is being added or waits to be (for "Stop"). */
export function writingNow(facts: PairFacts): boolean {
  const state = facts.mergeJob?.state;
  return state === "queued" || state === "running";
}

/** The share of agreeing windows (and how far apart they lie) that counts as sure (D150). Not yet checked on real seasons. */
const SURE_SHARE = 0.8;
const SURE_SPREAD_MS = 5;

export type Confidence = {
  tone: "success" | "warning";
  /** "97 %", "Other speed", "No reliable offset". */
  label: string;
  /** 0..1 for the bar; `null` without one. */
  share: number | null;
  /** "29 of 30 windows agree, within ±3 ms". */
  detail: string;
};

/** How far a measurement can be trusted: its verdict, the share of windows on the line and their spread. */
export function confidenceOf(result: AlignResult_Serialize): Confidence {
  const used = result.points.filter((p) => p.used);
  const share = result.points.length === 0 ? 0 : used.length / result.points.length;
  const agree = `${used.length} of ${result.points.length} windows agree`;
  switch (result.verdict) {
    case "constant": {
      const spread = used.reduce((most, p) => Math.max(most, Math.abs(p.offsetMs - result.offsetMs)), 0);
      const sure = share >= SURE_SHARE && spread <= SURE_SPREAD_MS;
      return {
        tone: sure ? "success" : "warning",
        label: `${Math.round(share * 100)} %`,
        share,
        detail: `${agree}, within ±${spread} ms`,
      };
    }
    case "tempo": {
      // Sure only with the frame rates known: a factor without them may be a measuring error (D174).
      const rates = result.frameRates?.[0] != null && result.frameRates[1] != null;
      if (!stretchable(result) || !rates) {
        return { tone: "warning", label: "Other speed", share, detail: `${agree}; the tracks run at different speeds` };
      }
      const line = fitLine(used);
      const spread =
        line === null
          ? 0
          : Math.round(used.reduce((most, p) => Math.max(most, Math.abs(p.offsetMs - (line.atZeroMs + line.slope * p.atMs))), 0));
      const sure = share >= SURE_SHARE && spread <= SURE_SPREAD_MS;
      const words = speedWords(result) ?? "";
      return {
        tone: sure ? "success" : "warning",
        label: `${Math.round(share * 100)} % · ${words.replace(" fps", "")}`,
        share,
        detail: `${agree}, within ±${spread} ms of the line; runs at another speed (${words})`,
      };
    }
    case "unsure":
      return { tone: "warning", label: "No reliable offset", share: null, detail: agree };
  }
}

/** The status column: what runs or ran for the pair, the newest first. */
export function statusOf(pair: Pair, facts: PairFacts): { text: string; tone: "muted" | "success" | "warning" | "error" } {
  if (!complete(pair)) return { text: "Missing a file", tone: "muted" };
  const merge = facts.mergePhase;
  // A job that could not start leaves no phase, only its message.
  if (merge === null && pair.state.mergeError !== null) return { text: pair.state.mergeError, tone: "error" };
  if (merge !== null) {
    if (merge.phase === "succeeded") return { text: "Written", tone: "success" };
    if (merge.phase === "running") return { text: merge.text, tone: "muted" };
    return { text: merge.text, tone: "error" };
  }
  const align = facts.alignPhase;
  if (align === null && pair.state.alignError !== null) return { text: pair.state.alignError, tone: "error" };
  if (align === null) return { text: "Not measured", tone: "muted" };
  if (align.phase === "running") return { text: align.percent === null ? align.text : `${align.text} ${align.percent} %`, tone: "muted" };
  if (align.phase === "ended") return { text: align.text, tone: "error" };
  return { text: "Measured", tone: "muted" };
}

/** Whether the row is ticked: as set by hand, else when its offset is sure and its track not added yet. */
export function isChecked(pair: Pair, facts: PairFacts): boolean {
  if (pair.state.checked !== null) return pair.state.checked;
  return complete(pair) && !facts.written && facts.result !== null && confidenceOf(facts.result).tone === "success";
}

/**
 * Why "Add tracks to N files" leaves a row out (D151); `null` when it writes it. Stricter than the
 * single view: the offset must be measured or typed, and "Replace source" does not fall back to a
 * new file for a reference that is no MKV.
 */
export function batchBlocker(
  pair: Pair,
  facts: PairFacts,
  target: MergeTarget,
  folder: NewFileFolder | null,
): string | null {
  if (facts.written) return "Already written; add it again in the episode";
  const off = writeBlocker({
    reference: pair.reference,
    other: pair.other,
    otherTrack: facts.addTrack,
    offset: facts.offsetMs,
    target,
    folder,
    writing: facts.mergePhase?.phase === "running",
  });
  if (off !== null) return off;
  // Not a track of another kind than chosen for all: choose one for this episode.
  if (facts.otherUse.kindMissing) return "No track of the kind chosen for all; choose one for this episode";
  if (facts.addUse.kindMissing) return "No track of the kind chosen to add; choose one in the episode";
  if (!facts.offsetChosen) return "Measure first or type the offset";
  return target === "replaceSource" ? replaceBlocker(pair.reference) : null;
}

/** The status a row shows: why a ticked row is left out, unless something runs or ran for it. */
export function shownStatus(
  pair: Pair,
  facts: PairFacts,
  blocked: string | null,
): { text: string; tone: "muted" | "success" | "warning" | "error" } {
  const status = statusOf(pair, facts);
  const running = facts.mergePhase?.phase === "running" || facts.alignPhase?.phase === "running";
  return blocked !== null && status.tone === "muted" && !running ? { text: blocked, tone: "warning" } : status;
}

/** The rows ticked, and of those the ones "Add tracks to N files" writes, in the order of the list. */
export function batchOf<R extends { pair: Pair; facts: PairFacts }>(
  rows: readonly R[],
  target: MergeTarget,
  folder: NewFileFolder | null,
): { ticked: R[]; ready: R[] } {
  const ticked = rows.filter((r) => isChecked(r.pair, r.facts));
  return { ticked, ready: ticked.filter((r) => batchBlocker(r.pair, r.facts, target, folder) === null) };
}
