/**
 * The bulk editor of a season or series (D128): which tracks its episodes share, where each one
 * is, and what a click on a row or a cell changes. A track is "the same" in two episodes when
 * kind, language in the file (with region: en-GB is not en-US) and, for subtitles, the kind Muxo
 * takes it for (Full, Forced, SDH, Commentary) match; for audio whether it is commentary. Codec and
 * name do not count, they only describe the row. Whether a track is kept the proposal says, so the
 * matrix shows the rules' removals as well as the user's.
 */
import type {
  LibraryFile_Serialize,
  SubtitleKind,
  TrackKind,
  TrackProposal_Serialize,
  Track_Serialize,
} from "@/bindings";
import { seasonLabel } from "@/lib/file-groups";
import { type ShownGroup, groupSeasons } from "@/lib/group-view";

type File = LibraryFile_Serialize;

/** What sets one row apart: a subtitle kind, "commentary" for audio, else nothing. */
export type BulkSort = SubtitleKind | "commentary" | null;

/** One track of one episode, as the bulk editor needs it. */
export type BulkTrack = {
  id: number;
  kind: TrackKind;
  /** Canonical language in the file; `null` for none. */
  language: string | null;
  sort: BulkSort;
  codec: string;
  name: string | null;
  keep: boolean;
  /** Kept or removed by the user, not by a rule. */
  manual: boolean;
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

export type BulkRow = {
  key: string;
  kind: TrackKind;
  language: string | null;
  sort: BulkSort;
  /** Its codecs and names across the episodes, first seen first. */
  codecs: string[];
  names: string[];
  /** Video and other tracks: shown, not changed here. */
  fixed: boolean;
  cells: BulkCell[];
  /** Episodes of the group that have it. */
  episodes: number;
  tracks: number;
  kept: number;
  members: BulkMember[];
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

const KIND_ORDER: Record<TrackKind, number> = { video: 0, audio: 1, subtitles: 2, other: 3 };

/** The bulk editor's view of one file's tracks; `null` while it is not analysed. */
export function bulkTracksOf(file: File): BulkTrack[] | null {
  if (file.status.status !== "ready") return null;
  return bulkTracks(file.status.tracks, file.status.proposal.tracks);
}

/** Each track with its proposal, in the file's order; a track without one is left out. */
export function bulkTracks(
  tracks: readonly Pick<Track_Serialize, "id" | "kind" | "name">[],
  proposals: readonly TrackProposal_Serialize[],
): BulkTrack[] {
  const byId = new Map(proposals.map((p) => [p.id, p]));
  return tracks.flatMap((track) => {
    const proposal = byId.get(track.id);
    if (proposal === undefined) return [];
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
        language: proposal.language.inFile,
        sort,
        codec: proposal.codec,
        name: track.name,
        keep: proposal.keep,
        manual: proposal.keepManual,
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
 * each kind in the order its tracks first appear.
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
  const first = (key: string) => members.get(key)?.[0]?.track;
  const sorted = [...order].sort((a, b) => {
    const ka = first(a)?.kind ?? "other";
    const kb = first(b)?.kind ?? "other";
    return KIND_ORDER[ka] - KIND_ORDER[kb] || order.indexOf(a) - order.indexOf(b);
  });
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
    return {
      key,
      kind: track.kind,
      language: track.language,
      sort: track.sort,
      codecs: [...new Set(list.map((m) => m.track.codec))],
      names: [...new Set(list.map((m) => m.track.name).filter((n): n is string => n !== null && n !== ""))],
      fixed: track.kind === "video" || track.kind === "other",
      cells,
      episodes: new Set(list.map((m) => m.path)).size,
      tracks: list.length,
      kept: list.filter((m) => m.track.keep).length,
      members: list,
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

/** "Subtitles · EN-GB · SDH", "Audio · DE", "Audio · EN · Commentary": what the row stands for. */
export function rowTitle(row: Pick<BulkRow, "kind" | "language" | "sort">): string {
  const kind = { video: "Video", audio: "Audio", subtitles: "Subtitles", other: "Other" }[row.kind];
  const sort = { full: "Full", forced: "Forced", sdh: "SDH", commentary: "Commentary" };
  const parts = [kind];
  if (row.kind !== "video") parts.push((row.language ?? "und").toUpperCase());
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

/** "Remove Subtitles · EN-GB · SDH in 22 episodes": the toast after a click and the button's tooltip. */
export function keepEditsText(row: BulkRow, edits: readonly KeepEdit[]): string {
  const episodes = new Set(edits.map((e) => e.path)).size;
  const verb = edits[0]?.keep ? "Keep" : "Remove";
  return `${verb} ${rowTitle(row)} in ${episodes} ${episodes === 1 ? "episode" : "episodes"}`;
}
