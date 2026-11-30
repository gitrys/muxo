import { useEffect, useRef } from "react";
import { commands, type Job_Serialize } from "@/bindings";
import { describeExtractEnded, isActiveExtract } from "@/lib/subtitle-extract";
import { showToast } from "@/lib/toasts";

/**
 * One message per subtitle exported as SRT (D65, D96) once its job ends: "Exported Film.ID3.de.srt"
 * with "Show in folder", "Added … as a track" without (only Muxo's copy), or why it failed. Only
 * jobs seen running in this window count, so old ones give no message after a start.
 */
export function useSubtitleSaved(jobs: Job_Serialize[]) {
  const watched = useRef<Set<number>>(new Set());
  useEffect(() => {
    for (const job of jobs) {
      if (isActiveExtract(job)) {
        watched.current.add(job.id);
        continue;
      }
      if (!watched.current.has(job.id)) continue;
      const ended = describeExtractEnded(job);
      if (ended === null) continue;
      watched.current.delete(job.id);
      showToast(
        ended.text,
        ended.saved ? "info" : "warning",
        ended.reveal
          ? {
              label: "Show in folder",
              run: () => {
                void commands.revealSavedSubtitle(job.id).then((result) => {
                  if (result.status === "error") showToast(result.error.message, "warning");
                });
              },
            }
          : undefined,
      );
    }
  }, [jobs]);
}
