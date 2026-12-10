import { useCallback, useState } from "react";

/** The file, subtitle track and audio track a sync worked on, to play the result (D100). */
export type SyncTarget = { path: string; trackId: number; audioTrackId: number };

/**
 * Remembers what each sync started in this window works on (D68), so the activity center (D193)
 * offers "Play" (mpv, D64) on its finished entry, against the audio it was synced to (D100). The
 * message once a sync ends is the center's entry now, no toast; a sync from before a restart has
 * no target and so no "Play".
 */
export function useSubtitleSynced() {
  const [targets, setTargets] = useState<ReadonlyMap<number, SyncTarget>>(new Map());

  /** Notes which file, track and audio track a sync job started in this window works on. */
  const remember = useCallback((jobId: number, path: string, trackId: number, audioTrackId: number) => {
    setTargets((before) => new Map(before).set(jobId, { path, trackId, audioTrackId }));
  }, []);

  return { remember, targets };
}
