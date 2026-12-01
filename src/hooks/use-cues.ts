import { useEffect, useSyncExternalStore } from "react";
import { commands } from "@/bindings";
import { unwrap } from "@/lib/backend";
import { CueCache, NO_CUES, noCues, type CueState } from "@/lib/cue-cache";
import type { BatchRow } from "@/lib/subtitle-batch";

/** The cues of the added subtitles, one store for the whole window (plan 23). */
export const cueCache = new CueCache((path, trackId) =>
  unwrap(() => commands.subtitleCues(path, trackId), "The cues could not be read"),
);

/**
 * The cues of `row` at `version` of Muxo's copy, from the shared store: read at once if not yet
 * there (the Subtitles tab reads ahead), kept on screen until a newer read comes. `unavailable`:
 * why the row has none to show (no SRT, copy missing), else null.
 */
export function useCues(row: BatchRow | null, version: string): CueState & { unavailable: string | null } {
  const unavailable = noCues(row);
  const path = row?.path ?? null;
  const trackId = row?.trackId ?? null;
  const wanted = unavailable === null;
  useEffect(() => {
    if (wanted && path !== null && trackId !== null) void cueCache.want(path, trackId, version);
  }, [wanted, path, trackId, version]);
  const state = useSyncExternalStore(cueCache.subscribe, () =>
    wanted && path !== null && trackId !== null ? cueCache.state(path, trackId) : NO_CUES,
  );
  return { ...state, unavailable };
}
