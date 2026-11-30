import { useCallback, useEffect, useRef } from "react";
import type { Job_Serialize } from "@/bindings";
import { describeSyncEnded, isActiveSync } from "@/lib/subtitle-sync";
import { showToast } from "@/lib/toasts";

/**
 * One message per sync (D68) once its job ends: the shift, or why the result was not taken, or why
 * it failed. A sync started in this window remembers its file, track and audio track, so its
 * message offers "Play" (mpv, D64) to check the result against the audio it was synced to (D100).
 */
export function useSubtitleSynced(
  jobs: Job_Serialize[],
  onPlay: (path: string, trackId: number, audioTrackId: number) => void,
) {
  const started = useRef<Map<number, { path: string; trackId: number; audioTrackId: number }>>(new Map());
  const watched = useRef<Set<number>>(new Set());
  const play = useRef(onPlay);
  useEffect(() => {
    play.current = onPlay;
  }, [onPlay]);

  useEffect(() => {
    for (const job of jobs) {
      if (isActiveSync(job)) {
        watched.current.add(job.id);
        continue;
      }
      if (!watched.current.has(job.id)) continue;
      const ended = describeSyncEnded(job);
      if (ended === null) continue;
      watched.current.delete(job.id);
      const target = started.current.get(job.id);
      started.current.delete(job.id);
      showToast(
        ended.text,
        ended.warning ? "warning" : "info",
        ended.applied && target
          ? { label: "Play", run: () => play.current(target.path, target.trackId, target.audioTrackId) }
          : undefined,
      );
    }
  }, [jobs]);

  /** Notes which file, track and audio track a sync job started in this window works on. */
  return useCallback((jobId: number, path: string, trackId: number, audioTrackId: number) => {
    started.current.set(jobId, { path, trackId, audioTrackId });
  }, []);
}
