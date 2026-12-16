/**
 * The bulk editor of a season or series (D128): which tracks its episodes share, where each one
 * is, and what a click on a row or a cell changes. A track is "the same" in two episodes when
 * kind, language as the proposal has it (with region: en-GB is not en-US; D157: a language the user
 * set moves the track to that row) and, for subtitles, the kind Muxo takes it for (Full, Forced,
 * SDH, Commentary) match; for audio whether it is commentary. Codec and name do not count, they
 * only describe the row. Whether a track is kept the proposal says, so the matrix shows the rules'
 * removals as well as the user's. An opened row also shows the flags Default, Original and Enabled
 * of its tracks and sets them the same way (D128 addendum, D157), and sets the language of all its
 * tracks (D157).
 */
import type {
  LibraryFile_Serialize,
  SubtitleKind,
  TrackKind,
  TrackProposal_Serialize,
  Track_Serialize,
} from "@/bindings";
import { seasonLabel } from "@/lib/file-groups";
import { formatFrameRate } from "@/lib/frame-rate";
import { type ShownGroup, groupSeasons } from "@/lib/group-view";

type File = LibraryFile_Serialize;

/** What sets one row apart: a subtitle kind, "commentary" for audio, else nothing. */
export type BulkSort = SubtitleKind | "commentary" | null;

/**
 * The flags the bulk editor sets. Forced, SDH and Commentary are not among them: they say what a
 * track is and so which row it stands in. Enabled neither: a kept track is always on (W1, D206).
 */
export type BulkFlag = "default" | "original";

export const BULK_FLAGS: readonly BulkFlag[] = ["default", "original"];

export const BULK_FLAG_TITLES: Record<BulkFlag, string> = {
  default: "Default",
  original: "Original",
};

/** A flag of one track as the proposal has it. */
export type BulkFlagValue = { on: boolean; manual: boolean };

/** One track of one episode, as the bulk editor needs it. */
export type BulkTrack = {
  id: number;
  kind: TrackKind;
  /** Canonical language as the proposal has it (the user's, else the file's); `null` for none. */
  language: string | null;
  sort: BulkSort;
  codec: string;
  /** Video tracks: the frame rate, e.g. "23.976 fps" (D163); `null` when unknown. */
  frameRate: string | null;
  name: string | null;
  keep: boolean;
  /** Kept or removed by the user, not by a rule. */
  manual: boolean;
  flags: Record<BulkFlag, BulkFlagValue>;
};

/** An episode (season view) or a season (series view). */
export type BulkColumn = { id: string; label: string; title: string; files: File[] };

/** One row's tracks in one column. */
export type BulkCell = {
  /** Its tracks there; usually 0 or 1 per episode. */
  tracks: number;
  kept: number;
  /** Episodes of the column that have the track. */
  episodes: number;
  /** Episodes of the column. */
  size: number;
  /** Episodes of the column not analysed yet, so it is not known whether they have it. */
  unknown: number;
  /** One of its tracks there is kept or removed by the user. */
  manual: boolean;
};

/** One track of one episode, by its file. */
export type BulkMember = { path: string; track: BulkTrack };

/**
 * A flag of a row in one column. It counts places: for Default an episode, because a player takes
 * one default track per kind and setting it on a second track there clears the first; for
 * Original and Enabled a track.
 */
export type BulkFlagCell = {
  places: number;
  on: number;
  /** Episodes of the column. */
  size: number;
  /** Episodes of the column not analysed yet. */
  unknown: number;
  /** One of its tracks there has the flag set by the user. */
  manual: boolean;
};

/** A flag of a row: shown under it once the row is opened. */
export type BulkFlagRow = {
  flag: BulkFlag;
  cells: BulkFlagCell[];
  places: number;
  on: number;
  /** Episodes where it is on. */
  onEpisodes: number;
};

export type BulkRow = {
  key: string;
  kind: TrackKind;
  language: string | null;
  sort: BulkSort;
  /** Its codecs, frame rates (video, D163) and names across the episodes, first seen first. */
  codecs: string[];
  frameRates: string[];
  names: string[];
  /** Video and other tracks: kept or removed and their flags are not changed here. */
  fixed: boolean;
  /** Opens to its language: audio, subtitles and video (D157); other tracks do not. */
  opens: boolean;
  cells: BulkCell[];
  /** Episodes of the group that have it. */
  episodes: number;
  tracks: number;
  kept: number;
  members: BulkMember[];
  /** Default, Original and Enabled; empty for a fixed row. */
  flags: BulkFlagRow[];
};

export type BulkView = {
  columns: BulkColumn[];
  rows: BulkRow[];
  /** Episodes of the group. */
  episodes: number;
  /** Episodes not analysed yet: their tracks are not in the rows. */
  unknown: number;
};

/** One keep or remove for the backend. */
export type KeepEdit = { path: string; trackId: number; keep: boolean };

/** One flag switched on or off for the backend. */
export type FlagEdit = { path: string; trackId: number; flag: BulkFlag; value: boolean };

const KIND_ORDER: Record<TrackKind, number> = { video: 0, audio: 1, subtitles: 2, other: 3 };

/** The bulk editor's view of one file's tracks; `null` while it is not analysed. */
export function bulkTracksOf(file: File): BulkTrack[] | null {
  if (file.status.status !== "ready") return null;
  return bulkTracks(file.status.tracks, file.status.proposal.tracks);
}

/**
 * Each track with its proposal, in the proposed order (by the profile's slots, kept tracks first;
 * D217): `bulkView` orders its rows by it. A proposal without its track is left out.
 */
export function bulkTracks(
  tracks: readonly (Pick<Track_Serialize, "id" | "kind" | "name"> & Partial<Pick<Track_Serialize, "frameDurationNs">>)[],
  proposals: readonly TrackProposal_Serialize[],
): BulkTrack[] {
  const byId = new Map(tracks.map((t) => [t.id, t]));
  return proposals.flatMap((proposal) => {
    const track = byId.get(proposal.id);
    if (track === undefined) return [];
    const sort: BulkSort =
      track.kind === "subtitles"
        ? (proposal.subtitleKind ?? "full")
        : track.kind === "audio" && proposal.commentary.value
          ? "commentary"
          : null;
    return [
      {
        id: track.id,
        kind: track.kind,
        language: proposal.language.value,
        sort,
        codec: proposal.codec,
        frameRate: formatFrameRate(track.frameDurationNs),
        name: track.name,
        keep: proposal.keep,
        manual: proposal.keepManual,
        flags: {
          default: { on: proposal.default.value, manual: proposal.default.manual },
          original: { on: proposal.original.value, manual: proposal.original.manual },
        },
      },
    ];
  });
}

function rowKey(track: BulkTrack): string {
  return `${track.kind}|${track.language ?? ""}|${track.sort ?? ""}`;
}

/** "E01", "E02-03"; the file's place in the season when the name tells no episode. */
function episodeLabel(file: File, index: number): string {
  const series = file.series;
  if (series === null || series.episode === null) return `#${index + 1}`;
  const pad = (n: number) => String(n).padStart(2, "0");
  return series.lastEpisode === null ? `E${pad(series.episode)}` : `E${pad(series.episode)}-${pad(series.lastEpisode)}`;
}

/** The columns: each episode of a season, or each season of a series. */
export function bulkColumns(group: ShownGroup): BulkColumn[] {
  if (group.kind === "season") {
    return group.season.files.map((file, index) => ({
      id: file.path,
      label: episodeLabel(file, index),
      title: file.name,
      files: [file],
    }));
  }
  return groupSeasons(group).map((season) => ({
    id: season.id,
    label: season.season === 0 ? "SP" : `S${String(season.season).padStart(2, "0")}`,
    title: seasonLabel(season.season),
    files: season.files,
  }));
}

/**
 * The rows of the bulk editor for `columns`, video first, then audio, subtitles and other tracks,
 * each kind in the order the proposals put its tracks (D217): `rowOrder` merges the order of every
 * episode, so a row missing in some episodes (a forced subtitle) still stands where the profile
 * puts it. `bulkSections` moves the rows removed everywhere below the others for the screen.
 */
export function bulkView(
  columns: readonly BulkColumn[],
  tracksOf: (file: File) => BulkTrack[] | null = bulkTracksOf,
): BulkView {
  const files = columns.flatMap((column) => column.files);
  const known = new Map(files.map((file) => [file.path, tracksOf(file)]));
  const order: string[] = [];
  const members = new Map<string, BulkMember[]>();
  for (const file of files) {
    for (const track of known.get(file.path) ?? []) {
      const key = rowKey(track);
      const list = members.get(key);
      if (list === undefined) {
        order.push(key);
        members.set(key, [{ path: file.path, track }]);
      } else {
        list.push({ path: file.path, track });
      }
    }
  }
  const kindOf = (key: string) => members.get(key)?.[0]?.track.kind ?? "other";
  const sequences = files.map((file) => known.get(file.path) ?? []);
  const sorted = rowOrder(order, sequences, (a, b) => KIND_ORDER[kindOf(a)] - KIND_ORDER[kindOf(b)]);
  const rows = sorted.map((key): BulkRow => {
    const list = members.get(key) ?? [];
    const track = list[0].track;
    const cells = columns.map((column): BulkCell => {
      const paths = new Set(column.files.map((f) => f.path));
      const here = list.filter((m) => paths.has(m.path));
      return {
        tracks: here.length,
        kept: here.filter((m) => m.track.keep).length,
        episodes: new Set(here.map((m) => m.path)).size,
        size: column.files.length,
        unknown: column.files.filter((f) => known.get(f.path) === null).length,
        manual: here.some((m) => m.track.manual),
      };
    });
    const fixed = track.kind === "video" || track.kind === "other";
    return {
      key,
      kind: track.kind,
      language: track.language,
      sort: track.sort,
      codecs: [...new Set(list.map((m) => m.track.codec))],
      frameRates: [...new Set(list.map((m) => m.track.frameRate).filter((r): r is string => r !== null))],
      names: [...new Set(list.map((m) => m.track.name).filter((n): n is string => n !== null && n !== ""))],
      fixed,
      opens: track.kind !== "other",
      cells,
      episodes: new Set(list.map((m) => m.path)).size,
      tracks: list.length,
      kept: list.filter((m) => m.track.keep).length,
      members: list,
      flags: fixed ? [] : BULK_FLAGS.map((flag) => flagRow(list, flag, columns, known)),
    };
  });
  return {
    columns: [...columns],
    rows,
    episodes: files.length,
    unknown: files.filter((f) => known.get(f.path) === null).length,
  };
}

/**
 * Merges the proposed order of every episode (`sequences`, each in its proposal's order) into one
 * order of the row keys `order` (first seen first). Each episode says which row comes before the
 * next; kept and removed tracks of an episode are not compared, since the proposal puts removed
 * ones last and one removal would otherwise move a row. Of the rows nothing has to come before,
 * the first by `kind`, then first seen, comes next; when episodes disagree (an order set by hand),
 * the first of the rest goes on.
 */
function rowOrder(
  order: readonly string[],
  sequences: readonly (readonly BulkTrack[])[],
  kind: (a: string, b: string) => number,
): string[] {
  const after = new Map<string, Set<string>>(order.map((key) => [key, new Set()]));
  const before = new Map<string, number>(order.map((key) => [key, 0]));
  for (const tracks of sequences) {
    for (const keep of [true, false]) {
      const keys = tracks.filter((t) => t.keep === keep).map(rowKey);
      for (let i = 1; i < keys.length; i++) {
        const [a, b] = [keys[i - 1], keys[i]];
        const next = after.get(a);
        if (a === b || next === undefined || next.has(b)) continue;
        next.add(b);
        before.set(b, (before.get(b) ?? 0) + 1);
      }
    }
  }
  const left = [...order].sort((a, b) => kind(a, b) || order.indexOf(a) - order.indexOf(b));
  const result: string[] = [];
  while (left.length > 0) {
    const free = left.findIndex((key) => before.get(key) === 0);
    const [key] = left.splice(free === -1 ? 0 : free, 1);
    result.push(key);
    for (const next of after.get(key) ?? []) before.set(next, (before.get(next) ?? 0) - 1);
  }
  // Kinds stay in their blocks even where a disagreement was broken.
  return result.sort(kind);
}

/** The rows as shown: those kept somewhere, then those removed in every place they are in (D136). */
export type BulkSections = { kept: BulkRow[]; removed: BulkRow[] };

/** Where each row stood, by key, while the order is held. */
export type BulkHold = { kept: readonly string[]; removed: readonly string[] };

/** Removed in every episode that has it. */
export function rowRemoved(row: Pick<BulkRow, "kept">): boolean {
  return row.kept === 0;
}

/**
 * Splits `rows` (in `bulkView`'s order) into rows kept somewhere and rows removed everywhere,
 * each part in that order. With `hold`, every row it names stays in its part and place, so a click
 * moves nothing under the pointer; a row it does not name goes by its state to the end of its part.
 */
export function bulkSections(rows: readonly BulkRow[], hold: BulkHold | null = null): BulkSections {
  if (hold === null) {
    return { kept: rows.filter((row) => !rowRemoved(row)), removed: rows.filter(rowRemoved) };
  }
  const byKey = new Map(rows.map((row) => [row.key, row]));
  const held = new Set([...hold.kept, ...hold.removed]);
  const place = (keys: readonly string[]) => keys.flatMap((key) => byKey.get(key) ?? []);
  const fresh = rows.filter((row) => !held.has(row.key));
  return {
    kept: [...place(hold.kept), ...fresh.filter((row) => !rowRemoved(row))],
    removed: [...place(hold.removed), ...fresh.filter(rowRemoved)],
  };
}

/** The keys of `sections`, to hold them in place. */
export function holdOf(sections: BulkSections): BulkHold {
  return { kept: sections.kept.map((row) => row.key), removed: sections.removed.map((row) => row.key) };
}

/**
 * What a click on `row` changes, in the files of `column` or (without one) everywhere: removes
 * its tracks there while any of them is kept, else keeps them all. Only tracks whose keep changes
 * are sent; an empty list means there is nothing to change.
 */
export function keepEdits(row: BulkRow, column: BulkColumn | null = null): KeepEdit[] {
  if (row.fixed) return [];
  const paths = column === null ? null : new Set(column.files.map((f) => f.path));
  const here = row.members.filter((m) => paths === null || paths.has(m.path));
  const keep = !here.some((m) => m.track.keep);
  return here.filter((m) => m.track.keep !== keep).map((m) => ({ path: m.path, trackId: m.track.id, keep }));
}

/** Where a flag counts: see `BulkFlagCell`. */
type FlagPlace = { path: string; members: BulkMember[]; on: boolean; manual: boolean };

function flagPlaces(members: readonly BulkMember[], flag: BulkFlag): FlagPlace[] {
  const place = (path: string, list: BulkMember[]): FlagPlace => ({
    path,
    members: list,
    on: list.some((m) => m.track.flags[flag].on),
    manual: list.some((m) => m.track.flags[flag].manual),
  });
  if (flag !== "default") return members.map((m) => place(m.path, [m]));
  const byPath = new Map<string, BulkMember[]>();
  for (const m of members) byPath.set(m.path, [...(byPath.get(m.path) ?? []), m]);
  return [...byPath].map(([path, list]) => place(path, list));
}

function flagRow(
  members: readonly BulkMember[],
  flag: BulkFlag,
  columns: readonly BulkColumn[],
  known: ReadonlyMap<string, BulkTrack[] | null>,
): BulkFlagRow {
  const places = flagPlaces(members, flag);
  const cells = columns.map((column): BulkFlagCell => {
    const paths = new Set(column.files.map((f) => f.path));
    const here = places.filter((p) => paths.has(p.path));
    return {
      places: here.length,
      on: here.filter((p) => p.on).length,
      size: column.files.length,
      unknown: column.files.filter((f) => known.get(f.path) === null).length,
      manual: here.some((p) => p.manual),
    };
  });
  return {
    flag,
    cells,
    places: places.length,
    on: places.filter((p) => p.on).length,
    onEpisodes: new Set(places.filter((p) => p.on).map((p) => p.path)).size,
  };
}

/**
 * What a click on `flag` of `row` changes, in the files of `column` or (without one) everywhere:
 * switches it on where it is off while it is off anywhere, else off everywhere. Default goes on
 * the first of the row's tracks in an episode only (see `BulkFlagCell`). Only tracks whose flag
 * changes are sent; the backend clears a default the user set on another track of the kind.
 */
export function flagEdits(row: BulkRow, flag: BulkFlag, column: BulkColumn | null = null): FlagEdit[] {
  if (row.fixed) return [];
  const paths = column === null ? null : new Set(column.files.map((f) => f.path));
  const here = row.members.filter((m) => paths === null || paths.has(m.path));
  const places = flagPlaces(here, flag);
  const value = places.some((p) => !p.on);
  return places
    .filter((p) => p.on !== value)
    .flatMap((p) => (value ? p.members.slice(0, 1) : p.members.filter((m) => m.track.flags[flag].on)))
    .map((m) => ({ path: m.path, trackId: m.track.id, flag, value }));
}

/** "Set Default on Audio · DE in 10 episodes": the toast after a click and the button's tooltip. */
export function flagEditsText(row: BulkRow, edits: readonly FlagEdit[]): string {
  const episodes = new Set(edits.map((e) => e.path)).size;
  const first = edits[0];
  const flag = BULK_FLAG_TITLES[first?.flag ?? "default"];
  const verb = first?.value === false ? "Clear" : "Set";
  return `${verb} ${flag} on ${rowTitle(row)} in ${episodes} ${episodes === 1 ? "episode" : "episodes"}`;
}

/** "Subtitles · EN-GB · SDH", "Audio · DE", "Audio · EN · Commentary": what the row stands for. */
export function rowTitle(row: Pick<BulkRow, "kind" | "language" | "sort">): string {
  const kind = { video: "Video", audio: "Audio", subtitles: "Subtitles", other: "Other" }[row.kind];
  const sort = { full: "Full", forced: "Forced", sdh: "SDH", commentary: "Commentary" };
  const parts = [kind];
  if (row.kind !== "other") parts.push((row.language ?? "und").toUpperCase());
  if (row.sort !== null) parts.push(sort[row.sort]);
  return parts.join(" · ");
}

/** How the bulk editor shows where the tracks are: a cell per episode or season, or a count. */
export type BulkLayout = "matrix" | "compact";

const LAYOUT_KEY = "muxo-bulk-layout";

/** The layout chosen last in this browser profile; the matrix without one. */
export function cachedBulkLayout(storage: Pick<Storage, "getItem"> | null = safeStorage()): BulkLayout {
  try {
    return storage?.getItem(LAYOUT_KEY) === "compact" ? "compact" : "matrix";
  } catch {
    // No storage, or it refuses: the matrix.
    return "matrix";
  }
}

export function cacheBulkLayout(layout: BulkLayout, storage: Pick<Storage, "setItem"> | null = safeStorage()): void {
  try {
    storage?.setItem(LAYOUT_KEY, layout);
  } catch {
    // Without storage the next start shows the matrix again.
  }
}

function safeStorage(): Storage | null {
  try {
    return window.localStorage;
  } catch {
    return null;
  }
}

/** One language set for the backend; `null` returns the track to the language in its file. */
export type LanguageEdit = { path: string; trackId: number; language: string | null };

/**
 * The language `typed` for every track of `row` (D157); empty or blank returns each to the
 * language in its file. Only tracks whose language changes are sent. The backend checks the code.
 */
export function languageEdits(row: BulkRow, typed: string): LanguageEdit[] {
  if (!row.opens) return [];
  const language = typed.trim() === "" ? null : typed.trim();
  return row.members
    .filter((m) => language === null || m.track.language !== language)
    .map((m) => ({ path: m.path, trackId: m.track.id, language }));
}

/** "Set the language of Audio · NB to no in 7 episodes": the toast after setting it. */
export function languageEditsText(row: BulkRow, edits: readonly LanguageEdit[]): string {
  const episodes = new Set(edits.map((e) => e.path)).size;
  const where = `${episodes} ${episodes === 1 ? "episode" : "episodes"}`;
  const language = edits[0]?.language ?? null;
  return language === null
    ? `Return the language of ${rowTitle(row)} to the file's in ${where}`
    : `Set the language of ${rowTitle(row)} to ${language} in ${where}`;
}

/** "Remove Subtitles · EN-GB · SDH in 22 episodes": the toast after a click and the button's tooltip. */
export function keepEditsText(row: BulkRow, edits: readonly KeepEdit[]): string {
  const episodes = new Set(edits.map((e) => e.path)).size;
  const verb = edits[0]?.keep ? "Keep" : "Remove";
  return `${verb} ${rowTitle(row)} in ${episodes} ${episodes === 1 ? "episode" : "episodes"}`;
}

/** A subtitle track of one episode that "Add as track without HI" takes (D66, D164). */
export type NoHiTarget = { path: string; trackId: number };

/**
 * What "Add as track without HI" does with a row of the bulk editor (D164): the subtitle tracks it
 * takes, and why it leaves out the others (an image subtitle, an added subtitle), each reason once
 * with its count, first seen first. The reasons are the backend's (`facts.subtitles`, D85); a
 * track without one is left to the backend, which refuses it when it must.
 */
export type NoHiPlan = {
  title: string;
  targets: NoHiTarget[];
  skipped: { reason: string; count: number }[];
};

export function noHiPlan(row: BulkRow, columns: readonly BulkColumn[]): NoHiPlan {
  const files = new Map(columns.flatMap((c) => c.files).map((f) => [f.path, f]));
  const targets: NoHiTarget[] = [];
  const skipped = new Map<string, number>();
  for (const { path, track } of row.members) {
    if (track.kind !== "subtitles") continue;
    const reason = files.get(path)?.facts.subtitles.find((c) => c.track === track.id)?.saveBlocked ?? null;
    if (reason === null) targets.push({ path, trackId: track.id });
    else skipped.set(reason, (skipped.get(reason) ?? 0) + 1);
  }
  return {
    title: rowTitle(row),
    targets,
    skipped: [...skipped].map(([reason, count]) => ({ reason, count })),
  };
}

const episodesText = (count: number) => `${count} ${count === 1 ? "episode" : "episodes"}`;

/** "Add as track without HI in 7 episodes"; without a count when it takes nothing. */
export function noHiLabel(plan: NoHiPlan): string {
  const episodes = new Set(plan.targets.map((t) => t.path)).size;
  return episodes === 0 ? "Add as track without HI" : `Add as track without HI in ${episodesText(episodes)}`;
}

/** "2 left out: A (1×) B (1×)", or the reason alone for one left out; `null` for none. */
function leftOutText(skipped: readonly { reason: string; count: number }[]): string | null {
  const total = skipped.reduce((sum, s) => sum + s.count, 0);
  if (total === 0) return null;
  if (total === 1) return `1 left out: ${skipped[0]?.reason ?? ""}`;
  const reasons = skipped.map((s) => (skipped.length === 1 ? s.reason : `${s.reason} (${s.count}×)`));
  return `${total} left out: ${reasons.join(" ")}`;
}

/** The note under the entry: what it leaves out and why; `null` when it takes every track. */
export function noHiNote(plan: NoHiPlan): string | null {
  return leftOutText(plan.skipped);
}

/** Why the entry cannot be chosen: it takes no track; `null` when it takes one. */
export function noHiBlocked(plan: NoHiPlan): string | null {
  if (plan.targets.length > 0) return null;
  return plan.skipped.map((s) => s.reason).join(" ") || "There is no subtitle track to take.";
}

/** A track the backend refused to queue, with its message. */
export type NoHiRefusal = { target: NoHiTarget; reason: string };

/**
 * The note after queueing (D164): in how many episodes the jobs run, and what was left out, by the
 * plan and by the backend's refusals (e.g. an episode in a remux); `warning` when anything was.
 */
export function noHiText(plan: NoHiPlan, refused: readonly NoHiRefusal[]): { text: string; warning: boolean } {
  const isRefused = (t: NoHiTarget) => refused.some((r) => r.target.path === t.path && r.target.trackId === t.trackId);
  const episodes = new Set(plan.targets.filter((t) => !isRefused(t)).map((t) => t.path)).size;
  const skipped = new Map(plan.skipped.map((s) => [s.reason, s.count]));
  for (const { reason } of refused) skipped.set(reason, (skipped.get(reason) ?? 0) + 1);
  const left = leftOutText([...skipped].map(([reason, count]) => ({ reason, count })));
  const done =
    episodes === 0
      ? `${plan.title} was not added without HI`
      : `Adding ${plan.title} without HI in ${episodesText(episodes)}`;
  return { text: left === null ? done : `${done}. ${left}`, warning: left !== null };
}
