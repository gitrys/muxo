import {
  TEXT_SUBTITLE_CODECS,
  VIDEO_EXTENSIONS,
  type AlignResult_Serialize,
  type AudioWish_Deserialize,
  type Hear,
  type Job_Serialize,
  type MergeTarget,
  type NewFileFolder,
  type PitchMode,
  type SoundReady,
  type SpeedChange_Deserialize,
  type SpeechLane,
  type SpeechSide,
  type SpeechSource,
  type Stretch,
  type StretchFormat,
  type Track_Serialize,
} from "@/bindings";
import { fileName } from "@/components/season-subtitles-dialog";
import type { Span } from "@/lib/audio-view";
import { languageLabel } from "@/lib/language-dialog";
import { selectsText, type SelectAllTarget } from "@/lib/select-all";
import { actionOf, AUDIO_SYNC_SHORTCUTS, type AudioSyncAction, type KeyLike } from "@/lib/shortcuts";

/**
 * The "Audio sync" tab (D141, D142): lining up a second audio track with a reference and adding
 * it, moved by the offset. What the tab shows and allows, as plain functions; the component only
 * holds the state.
 */

/** Bare audio files that can be the track to add (each is one track, id 0, for mkvmerge). */
export const AUDIO_EXTENSIONS = [
  "ac3",
  "eac3",
  "ec3",
  "dts",
  "thd",
  "truehd",
  "flac",
  "aac",
  "m4a",
  "mp3",
  "ogg",
  "opus",
  "wav",
  "mka",
] as const;

export type Slot = "reference" | "other";

/** What the file dialog of a slot offers: the reference is a video, the track to add either. */
export function pickFilters(slot: Slot): { name: string; extensions: string[] }[] {
  const videos = [...VIDEO_EXTENSIONS];
  if (slot === "reference") return [{ name: "Videos", extensions: videos }];
  const audio = [...AUDIO_EXTENSIONS];
  return [
    { name: "Videos and audio files", extensions: [...new Set([...videos, ...audio])] },
    { name: "Audio files", extensions: audio },
    { name: "Videos", extensions: videos },
  ];
}

/** Channels as people say them: 2 → "2.0", 6 → "5.1"; `null` when unknown. */
export function channelsLabel(channels: number | null): string | null {
  if (channels === null) return null;
  const named: Record<number, string> = { 1: "1.0", 2: "2.0", 6: "5.1", 8: "7.1" };
  return named[channels] ?? `${channels} ch`;
}

export type TrackOption = { id: number; label: string };

/**
 * The audio tracks of a file for the track choice, numbered among the audio tracks as the track
 * table does: "1 · German · AC-3 · 5.1 · “Deutsch”".
 */
export function trackOptions(tracks: readonly Track_Serialize[], names: ReadonlyMap<string, string>): TrackOption[] {
  return tracks
    .filter((t) => t.kind === "audio")
    .map((track, index) => {
      const code = track.languageIetf ?? track.language;
      const parts = [
        String(index + 1),
        code === null ? null : languageLabel(names, code),
        track.codec,
        channelsLabel(track.channels),
        track.name ? `“${track.name}”` : null,
      ];
      return { id: track.id, label: parts.filter((p) => p !== null && p !== "").join(" · ") };
    });
}

/** A subtitle track as a source of speech (D144); `blocked` says why it cannot be one. */
export type SpeechOption = { id: number; label: string; short: string; blocked: string | null };

/** Why an image subtitle cannot tell where someone speaks. */
export const IMAGE_SUBTITLE = "An image subtitle: speech is read from text subtitles only.";

/**
 * The subtitle tracks of a file as sources of speech, numbered among the subtitle tracks:
 * "1 · German · SubRip/SRT · 412 lines · forced · “Deutsch”". Image subtitles are offered but
 * blocked.
 */
export function speechOptions(tracks: readonly Track_Serialize[], names: ReadonlyMap<string, string>): SpeechOption[] {
  return tracks
    .filter((t) => t.kind === "subtitles")
    .map((track, index) => {
      const code = track.languageIetf ?? track.language;
      const lines = track.cues === null ? null : `${track.cuesEstimated ? "~" : ""}${track.cues.toLocaleString("en")} lines`;
      const parts = [
        String(index + 1),
        code === null ? null : languageLabel(names, code),
        track.codec,
        lines,
        track.flags.forced ? "forced" : null,
        track.name ? `“${track.name}”` : null,
      ];
      const text = TEXT_SUBTITLE_CODECS.some((codec) => codec.toLowerCase() === track.codec.toLowerCase());
      return {
        id: track.id,
        label: parts.filter((p) => p !== null && p !== "").join(" · "),
        short: [code === null ? `Subtitle ${index + 1}` : languageLabel(names, code), track.flags.forced ? "forced" : null]
          .filter((p) => p !== null)
          .join(" · "),
        blocked: text ? null : IMAGE_SUBTITLE,
      };
    });
}

/** The sources of speech chosen for one file: they count only while that file is chosen. */
export type SpeechChoice = { path: string; tracks: number[]; files: string[] };

/** The choice for the file at `path`, empty if it was made for another file. */
export function speechFor(choice: SpeechChoice | null, path: string | null): SpeechChoice | null {
  if (path === null) return null;
  return choice !== null && choice.path === path ? choice : { path, tracks: [], files: [] };
}

/** The sources as the request sends them; only tracks the file has, as text subtitles. */
export function speechSources(choice: SpeechChoice | null, options: readonly SpeechOption[]): SpeechSource[] {
  if (choice === null) return [];
  const usable = new Set(options.filter((o) => o.blocked === null).map((o) => o.id));
  return [
    ...choice.tracks.filter((id) => usable.has(id)).map((id): SpeechSource => ({ kind: "track", id })),
    ...choice.files.map((path): SpeechSource => ({ kind: "file", path })),
  ];
}

/** `list` with `item` in it (once) or without it. */
export function withItem<T>(list: readonly T[], item: T, on: boolean): T[] {
  const without = list.filter((x) => x !== item);
  return on ? [...without, item] : without;
}

/** True when the subtitles chosen now are not those the measurement read (D144): its lines are shown until measured again. */
export function speechChanged(
  result: AlignResult_Serialize,
  now: { reference: readonly SpeechSource[]; other: readonly SpeechSource[] },
): boolean {
  const read = (side: SpeechSide) => JSON.stringify(result.speech.filter((lane) => lane.side === side).map((lane) => lane.source));
  return read("reference") !== JSON.stringify(now.reference) || read("other") !== JSON.stringify(now.other);
}

/** The name of a lane in the dock: the subtitle track's language, or the file's name. */
export function laneLabel(lane: SpeechLane, options: readonly SpeechOption[]): string {
  if (lane.source.kind === "file") return fileName(lane.source.path);
  const id = lane.source.id;
  const option = options.find((o) => o.id === id);
  return option === undefined ? `Track ${id}` : option.short;
}

/**
 * What "Speech from" holds while folded in (D145): the chosen subtitle tracks the file has as text
 * subtitles, in its order, then the files' names; "None" without any.
 */
export function speechSummary(
  options: readonly SpeechOption[],
  tracks: readonly number[],
  files: readonly string[],
): string {
  const chosen = options.filter((o) => o.blocked === null && tracks.includes(o.id)).map((o) => o.short);
  const all = [...chosen, ...files.map(fileName)];
  return all.length === 0 ? "None" : all.join(", ");
}

/** The track a file starts with: its default audio track, else its first; `null` without audio. */
export function preferredTrack(tracks: readonly Track_Serialize[]): number | null {
  const audio = tracks.filter((t) => t.kind === "audio");
  return (audio.find((t) => t.flags.default) ?? audio[0])?.id ?? null;
}

/** Language and name the new track starts with: the chosen track's own (IETF before ISO 639-2). */
export function defaultsFor(track: Track_Serialize | undefined): { language: string; name: string } {
  return { language: track?.languageIetf ?? track?.language ?? "", name: track?.name ?? "" };
}

/** The most milliseconds the field takes (10 hours), far beyond any real offset. */
const MAX_OFFSET_MS = 36_000_000;

/** An offset as typed, in whole milliseconds with an optional sign; `null` if it is none. */
export function parseOffset(text: string): number | null {
  const match = /^\s*([+\-−]?)\s*(\d{1,8})\s*$/.exec(text);
  if (match === null) return null;
  const value = Number(match[2]) * (match[1] === "-" || match[1] === "−" ? -1 : 1);
  if (Math.abs(value) > MAX_OFFSET_MS) return null;
  // No "-0".
  return value === 0 ? 0 : value;
}

/** An offset in seconds for reading: "−1.250 s", "+0.480 s", "0.000 s". */
export function formatOffset(ms: number): string {
  const sign = ms < 0 ? "−" : ms > 0 ? "+" : "";
  return `${sign}${(Math.abs(ms) / 1000).toFixed(3)} s`;
}

/** Where a job of the tab stands, for the line beside its button. */
export type JobPhase =
  | { phase: "running"; text: string; percent: number | null }
  | { phase: "succeeded"; text: string }
  | { phase: "ended"; text: string };

/**
 * The state of the tab's job `job`; `undefined` (not in the list yet, right after starting) counts
 * as waiting. `what` names the work in the messages: "Measuring", "Adding the track".
 */
export function jobPhase(job: Job_Serialize | undefined, what: string): JobPhase {
  if (job === undefined || job.state === "queued") return { phase: "running", text: "Waiting…", percent: null };
  switch (job.state) {
    case "running":
      return {
        phase: "running",
        text: job.message ?? `${what}…`,
        percent: job.progress === null ? null : Math.round(job.progress * 100),
      };
    case "succeeded":
      return { phase: "succeeded", text: job.message ?? "Done." };
    case "failed":
      return { phase: "ended", text: `${what} failed: ${job.error ?? job.message ?? "unknown error"}` };
    case "cancelled":
      return { phase: "ended", text: `${what} was cancelled.` };
    case "interrupted":
      return { phase: "ended", text: `${what} stopped when Muxo closed.` };
  }
}

/** The measurement a succeeded job reports; `null` for any other job or state. */
export function alignResultOf(job: Job_Serialize | undefined): AlignResult_Serialize | null {
  return job?.state === "succeeded" && job.outcome?.kind === "audioAligned" ? job.outcome.result : null;
}

/** A frame rate as written on discs: 25, 23.976, 24. */
function fps(rate: number | null): string | null {
  return rate === null ? null : String(Number(rate.toFixed(3)));
}

/** How far Muxo stretches a track (D174, `RATIO_RANGE` in `audio_merge.rs`). */
const RATIO_LOW = 0.8;
const RATIO_HIGH = 1.25;

/** The speed change of a measurement in words: "25 → 23.976 fps", else the factor "×1.0427"; `null` without one. */
export function speedWords(result: AlignResult_Serialize): string | null {
  const [other, reference] = result.frameRates ?? [null, null];
  if (fps(other) !== null && fps(reference) !== null) return `${fps(other)} → ${fps(reference)} fps`;
  return result.ratio === null ? null : `×${result.ratio.toFixed(4)}`;
}

/** A measurement of another speed whose track Muxo can stretch (D174): a factor in its range, not 1. */
export function stretchable(result: AlignResult_Serialize | null): boolean {
  const ratio = result?.ratio ?? null;
  return (
    result?.verdict === "tempo" &&
    ratio !== null &&
    Number.isFinite(ratio) &&
    ratio >= RATIO_LOW &&
    ratio <= RATIO_HIGH &&
    Math.abs(ratio - 1) > 1e-9
  );
}

/**
 * What a measurement says (D142): its tone, a title, a detail line, and whether its offset fills
 * the offset field. A constant offset does; with another speed the offset belongs to the stretched
 * track, so it does while the track is stretched (D174). An unsure one is no offset to go by.
 */
export function resultSummary(
  result: AlignResult_Serialize,
  /** The track is stretched when added (D174); only counts for another speed. */
  stretching = true,
): {
  tone: "success" | "warning";
  title: string;
  detail: string;
  adopt: boolean;
} {
  const agree = `${result.points.filter((p) => p.used).length} of ${result.points.length} windows agree`;
  switch (result.verdict) {
    case "constant":
      return { tone: "success", title: `Constant offset: ${formatOffset(result.offsetMs)}`, detail: agree, adopt: true };
    case "tempo": {
      const words = speedWords(result);
      const speed = `Runs at another speed${words === null ? "" : ` (${words})`}`;
      if (!stretchable(result)) {
        return {
          tone: "warning",
          title: speed,
          detail: `${agree}. Muxo stretches a track by a factor from ${RATIO_LOW} to ${RATIO_HIGH} only; moved alone it fits only one place.`,
          adopt: false,
        };
      }
      return stretching
        ? {
            tone: "success",
            title: `${speed}: stretched, ${formatOffset(result.offsetMs)}`,
            detail: `${agree}. The track is stretched to the reference's speed and re-encoded when added.`,
            adopt: true,
          }
        : {
            tone: "warning",
            title: speed,
            detail: `${agree}. Moved alone it fits only one place; stretch it under “New track”.`,
            adopt: false,
          };
    }
    case "unsure":
      return {
        tone: "warning",
        title: "No reliable offset",
        detail: `${agree}. The tracks may not match, or they differ in cut.`,
        adopt: false,
      };
  }
}

/** The warning beside "Add track" when the measurement found another speed and the track is not stretched. */
export function writeWarning(result: AlignResult_Serialize | null, stretching: boolean): string | null {
  if (result?.verdict !== "tempo" || (stretching && stretchable(result))) return null;
  return "The tracks run at different speeds: moved alone, they drift apart.";
}

/**
 * The stretch "Add track" asks for (D174): the measured factor with the pitch and format chosen,
 * while the track is stretched; `null` for a constant offset or when it is not.
 */
export function speedOf(
  result: AlignResult_Serialize | null,
  stretching: boolean,
  pitch: PitchMode,
  format: StretchFormat,
): SpeedChange_Deserialize | null {
  if (!stretching || result === null || !stretchable(result)) return null;
  return { ratio: result.ratio, pitch, format };
}

/** The stretch in the line above the waves: "stretched 25 → 23.976 fps, Resample, FLAC". */
export function stretchSummary(result: AlignResult_Serialize, speed: SpeedChange_Deserialize): string {
  const pitch = speed.pitch === "keepPitch" ? "Keep pitch" : "Resample";
  const format = speed.format === "ac3" ? "AC-3" : speed.format === "opus" ? "Opus" : "FLAC";
  const by = speedWords(result);
  return [by === null ? "stretched" : `stretched ${by}`, pitch, format].join(", ");
}

/** The file's name without its last extension. */
function stemOf(name: string): string {
  const dot = name.lastIndexOf(".");
  return dot > 0 ? name.slice(0, dot) : name;
}

/** The folder of a path (Windows or Linux), without the trailing separator. */
export function folderOf(path: string): string {
  const cut = Math.max(path.lastIndexOf("/"), path.lastIndexOf("\\"));
  const folder = path.slice(0, cut);
  // A root keeps its separator: "/", "C:\".
  return folder === "" || /^[A-Za-z]:$/.test(folder) ? path.slice(0, cut + 1) : folder;
}

/** Only a Matroska file can be replaced (the backend writes MKV); why not, or `null`. */
export function replaceBlocker(reference: string | null): string | null {
  if (reference === null) return null;
  return /\.mkv$/i.test(reference) ? null : "Only an MKV file can be replaced; choose “New file”.";
}

export type FolderChoice = NewFileFolder["kind"];

/**
 * The folder of a new file as the request sends it (D142 addendum): the output folder only while
 * one is set (else beside the reference, as the choice then shows), a chosen folder only once one
 * was chosen (`null` until then).
 */
export function newFileFolder(choice: FolderChoice, outputDir: string | null, chosen: string | null): NewFileFolder | null {
  if (choice === "outputFolder") return outputDir === null ? { kind: "besideReference" } : { kind: "outputFolder" };
  if (choice === "chosen") return chosen === null ? null : { kind: "chosen", path: chosen };
  return { kind: "besideReference" };
}

/** Where "Add track" writes, as the line under the choice says it; names as the backend gives them. */
export function targetText(
  target: MergeTarget,
  folder: NewFileFolder | null,
  reference: string,
  outputDir: string | null,
): string {
  const name = fileName(reference);
  if (target === "replaceSource") return `Replaces ${name}; the original goes to the Recycle Bin.`;
  if (folder === null) return "Choose the folder for the new file.";
  const stem = folder.kind === "besideReference" ? `${stemOf(name)}.merged` : stemOf(name);
  const where =
    folder.kind === "chosen" ? folder.path : folder.kind === "besideReference" ? folderOf(reference) : (outputDir ?? "the output folder");
  return `Writes ${stem}.mkv to ${where}; if that name is taken, ${stem} (2).mkv and so on.`;
}

/**
 * What "Add track" writes, in one short line for the bar above the waves (D149): offset,
 * language, name and where, e.g. "+6.011 s · de · Deutsch · new file in the output folder".
 */
export function newTrackSummary(state: {
  offsetMs: number | null;
  language: string;
  name: string;
  target: MergeTarget;
  folder: NewFileFolder | null;
  /** How the track is stretched (D174), from `stretchSummary`; `null` when it is not. */
  stretch?: string | null;
}): string {
  const offset = state.offsetMs === null ? "no valid offset" : formatOffset(state.offsetMs);
  const language = state.language.trim() === "" ? "own language" : state.language.trim();
  const name = state.name.trim() === "" ? "own name" : state.name.trim();
  const where =
    state.target === "replaceSource"
      ? "replaces the reference"
      : state.folder === null
        ? "new file, folder to choose"
        : state.folder.kind === "outputFolder"
          ? "new file in the output folder"
          : state.folder.kind === "besideReference"
            ? "new file beside the reference"
            : `new file in ${fileName(state.folder.path)}`;
  return [offset, ...(state.stretch == null ? [] : [state.stretch]), language, name, where].join(" · ");
}

/** The question before replacing the reference. */
export function replaceQuestion(reference: string): string {
  return `Replace ${fileName(reference)}? The original goes to the Recycle Bin.`;
}

/** What "Measure offset" needs, and why it is off; `null` when it can start. */
export function measureBlocker(state: {
  reference: string | null;
  referenceTrack: number | null;
  other: string | null;
  otherTrack: number | null;
  measuring: boolean;
}): string | null {
  if (state.measuring) return "The offset is being measured";
  if (state.reference === null) return "Choose the reference file first";
  if (state.referenceTrack === null) return "Choose an audio track of the reference";
  if (state.other === null) return "Choose the other release first";
  if (state.otherTrack === null) return "Choose the audio track to sync against";
  return null;
}

/** What "Add track" needs, and why it is off; `null` when it can start. */
export function writeBlocker(state: {
  reference: string | null;
  other: string | null;
  otherTrack: number | null;
  offset: number | null;
  target: MergeTarget;
  folder: NewFileFolder | null;
  writing: boolean;
}): string | null {
  if (state.writing) return "The track is being added";
  if (state.reference === null) return "Choose the reference file first";
  if (state.other === null) return "Choose the other release first";
  if (state.otherTrack === null) return "Choose the audio track to add";
  if (state.offset === null) return "Enter the offset in whole milliseconds, e.g. -1250";
  if (state.target === "newFile" && state.folder === null) return "Choose the folder for the new file";
  return null;
}

/** What the backend said of the sound of the pair (D155), or why asking it failed. */
export type SoundAnswer = SoundReady | { state: "failed"; message: string };

/** Whether the sound of the pair can be heard (D155), as the tab knows it. */
export type SoundStatus =
  | { state: "asking" }
  | { state: "ready" }
  | { state: "preparing"; percent: number | null }
  | { state: "noOutput"; message: string }
  | { state: "failed"; message: string };

/** The sound from the backend's answer (`null`: not yet) and the job preparing it, if any. */
export function soundStatus(
  answer: SoundAnswer | null,
  job: Pick<Job_Serialize, "state" | "progress" | "message"> | undefined,
): SoundStatus {
  if (answer === null) return { state: "asking" };
  if (answer.state !== "preparing") return answer;
  if (job === undefined || job.state === "queued" || job.state === "running" || job.state === "succeeded") {
    const progress = job?.state === "running" ? job.progress : null;
    return { state: "preparing", percent: progress === null ? null : Math.round(progress * 100) };
  }
  return {
    state: "failed",
    message: job.state === "cancelled" ? "Preparing the sound was cancelled; open the episode again to hear it." : (job.message ?? "Preparing the sound failed."),
  };
}

/** Why ▶ Play is off (D146, D155); `null` when it can play. */
export function playBlocker(state: { measured: boolean; offset: number | null; sound: SoundStatus }): string | null {
  if (!state.measured) return "Measure the offset first, then play both tracks together";
  if (state.offset === null) return "Enter the offset in whole milliseconds, e.g. -1250";
  switch (state.sound.state) {
    case "ready":
      return null;
    case "asking":
      return "Looking for the sound of both tracks…";
    case "preparing":
      return state.sound.percent === null
        ? "Preparing the sound of both tracks…"
        : `Preparing the sound of both tracks… ${state.sound.percent} %`;
    case "noOutput":
    case "failed":
      return state.sound.message;
  }
}

/** The ears as shown beside their slider (D155): the reference's share on the left, then the right. */
export function earsLabel(ears: number): string {
  return `${ears}/${100 - ears}`;
}

/** Where ▶ Play starts (D146): at the line; with a mark, at its start when the line is outside it. */
export function playFrom(cursorMs: number | null, mark: Span | null): number {
  if (mark !== null && (cursorMs === null || cursorMs < mark.fromMs || cursorMs >= mark.toMs)) return mark.fromMs;
  return cursorMs ?? 0;
}

/** The marked stretch as played: once, or again and again with Loop; none without a mark. */
export function stretchOf(mark: Span | null, loop: boolean): Stretch | null {
  if (mark === null || mark.toMs <= mark.fromMs) return null;
  return { fromMs: mark.fromMs, toMs: mark.toMs, looped: loop };
}

/** The two tracks played (D146), as the measurement names them. */
export type PlayLanes = { reference: { path: string; track: number }; other: { path: string; track: number } };
/** What the tab sets of the sound: the offset, what is heard and on which ear (D155), the stretch. */
/** `ratio`: the track to add plays stretched as when written (D174); `null` as it is. */
export type PlaySound = { offsetMs: number; hear: Hear; ears: number; stretch: Stretch | null; ratio: number | null };

/** What is asked of Muxo's sound (D155): the sound, playing or not, and where to jump (`null`: stay). */
export function wishOf(lanes: PlayLanes, sound: PlaySound, playing: boolean, atMs: number | null): AudioWish_Deserialize {
  return {
    referencePath: lanes.reference.path,
    referenceTrackId: lanes.reference.track,
    addPath: lanes.other.path,
    addTrackId: lanes.other.track,
    offsetMs: sound.offsetMs,
    hear: sound.hear,
    ears: sound.ears,
    stretch: sound.stretch,
    ratio: sound.ratio,
    playing,
    atMs,
  };
}

/** Whether `wish` already asks for `sound`, so a change in the tab need not be sent again. */
export function sameSound(wish: AudioWish_Deserialize, sound: PlaySound): boolean {
  const asked = wish.stretch ?? null;
  const wanted = sound.stretch;
  const sameStretch =
    asked === null || wanted === null
      ? asked === wanted
      : asked.fromMs === wanted.fromMs && asked.toMs === wanted.toMs && asked.looped === wanted.looped;
  return (
    wish.offsetMs === sound.offsetMs &&
    wish.hear === sound.hear &&
    wish.ears === sound.ears &&
    (wish.ratio ?? null) === sound.ratio &&
    sameStretch
  );
}

/** The parts of the focused element that decide whether a key of the tab belongs to it. */
export type KeyTarget = (NonNullable<SelectAllTarget> & { role?: string | null }) | null;

/** Keys that a focused control uses itself: a button or a box with Space, a slider or switch with the arrows. */
const CONTROL_KEYS = new Set([" ", "ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown"]);
const CONTROL_TAGS = new Set(["BUTTON", "INPUT", "SELECT", "TEXTAREA", "A", "SUMMARY"]);
const CONTROL_ROLES = new Set([
  "button",
  "checkbox",
  "combobox",
  "listbox",
  "menuitem",
  "option",
  "radio",
  // The resize lines between the areas (ta04 A10): the arrows resize while one has the focus.
  "separator",
  "slider",
  "spinbutton",
  "switch",
  "tab",
]);

function usesKeys(target: KeyTarget): boolean {
  if (target === null) return false;
  if (CONTROL_TAGS.has(target.tagName?.toUpperCase() ?? "")) return true;
  return target.role != null && CONTROL_ROLES.has(target.role);
}

/**
 * What a key does in the Audio sync tab (D147), or nothing: not while a dialog or menu is open,
 * not in a text field (the offset field keeps its digits, `.` and `-`), not when another handler
 * took the key already; Space and the arrows stay with a focused control that uses them.
 */
export function audioSyncKeyAction(
  event: KeyLike & { defaultPrevented: boolean },
  target: KeyTarget,
  overlayOpen: boolean,
): AudioSyncAction | null {
  if (event.defaultPrevented || overlayOpen || selectsText(target)) return null;
  const action = actionOf(AUDIO_SYNC_SHORTCUTS, event);
  if (action === null || (CONTROL_KEYS.has(event.key) && usesKeys(target))) return null;
  return action;
}

/** Whether holding the key repeats it: moving the line and the offset, not Play, Hear or Loop. */
export function keyRepeats(action: AudioSyncAction): boolean {
  return action !== "play" && action !== "loop" && !action.startsWith("hear");
}

/** A field as the request sends it: empty means the track keeps its own value. */
export function keptIfEmpty(text: string): string | null {
  const trimmed = text.trim();
  return trimmed === "" ? null : trimmed;
}
