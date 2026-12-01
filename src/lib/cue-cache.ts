import type { CueRow } from "@/bindings";
import { messageOf } from "@/lib/backend";
import type { BatchRow } from "@/lib/subtitle-batch";

/** Why the cues of `row` cannot be shown, else null. */
export function noCues(row: BatchRow | null): string | null {
  if (row === null) return "No subtitle is open.";
  if (row.missing) return "Muxo's copy of this subtitle is missing.";
  if (!row.srt) return "Muxo shows the cues of SRT subtitles only.";
  return null;
}

/** The cues of one subtitle as shown: `null` until first read; a failed read keeps the last cues. */
export type CueState = { cues: CueRow[] | null; error: string | null };

export const NO_CUES: CueState = { cues: null, error: null };

/** One subtitle to read: the video, its added subtitle, and the version of Muxo's copy. */
export type CueItem = { path: string; trackId: number; version: string };

type Entry = {
  version: string;
  state: CueState;
  /** The newest read; an older answer that comes later is dropped. */
  request: number;
  pending: Promise<void> | null;
};

const keyOf = (path: string, trackId: number) => `${trackId}:${path}`;

/**
 * The cues of the added subtitles, read once and shared by the editor's cue list and Timing tab
 * (D108 addendum, plan 23). `version` stands for Muxo's copy (cue count, newest job, restore): a
 * new version reads again, and the cues shown stay until the answer, so nothing flickers. A change
 * the version does not show (moving the lines by hand, "Apply") calls `refresh`. `prefetch` reads
 * the subtitles of the list one after another, so opening one shows its cues at once.
 */
export class CueCache {
  private readonly entries = new Map<string, Entry>();
  private readonly listeners = new Set<() => void>();
  private requests = 0;

  constructor(private readonly read: (path: string, trackId: number) => Promise<CueRow[]>) {}

  subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  };

  /** The cues as now; the same object until they change. */
  state(path: string, trackId: number): CueState {
    return this.entries.get(keyOf(path, trackId))?.state ?? NO_CUES;
  }

  /** Makes sure the cues of `version` are there or coming; resolves when they are. */
  want(path: string, trackId: number, version: string): Promise<void> {
    const key = keyOf(path, trackId);
    const entry = this.entries.get(key);
    if (entry !== undefined && entry.version === version) return entry.pending ?? Promise.resolve();
    return this.load(key, path, trackId, version, entry?.state ?? NO_CUES);
  }

  /** Muxo's copy changed in a way its version does not show ("Apply"): reads it again now. */
  refresh(path: string, trackId: number): Promise<void> {
    const key = keyOf(path, trackId);
    const entry = this.entries.get(key);
    if (entry === undefined) return Promise.resolve();
    return this.load(key, path, trackId, entry.version, entry.state);
  }

  /** Forgets the subtitles no longer in `items` (left the list). */
  keep(items: readonly CueItem[]): void {
    const kept = new Set(items.map((i) => keyOf(i.path, i.trackId)));
    for (const key of [...this.entries.keys()]) if (!kept.has(key)) this.entries.delete(key);
  }

  /** Reads `items` one after another, in the background; the function returned stops it. */
  prefetch(items: readonly CueItem[]): () => void {
    let stopped = false;
    void (async () => {
      for (const item of items) {
        if (stopped) return;
        await this.want(item.path, item.trackId, item.version);
      }
    })();
    return () => {
      stopped = true;
    };
  }

  private load(key: string, path: string, trackId: number, version: string, shown: CueState): Promise<void> {
    const request = ++this.requests;
    const pending = this.read(path, trackId).then(
      (cues) => this.settle(key, request, { cues, error: null }),
      (e: unknown) => this.settle(key, request, { cues: shown.cues, error: messageOf(e) }),
    );
    this.entries.set(key, { version, state: shown, request, pending });
    return pending;
  }

  private settle(key: string, request: number, state: CueState): void {
    const entry = this.entries.get(key);
    if (entry === undefined || entry.request !== request) return;
    this.entries.set(key, { ...entry, state, pending: null });
    for (const listener of this.listeners) listener();
  }
}
