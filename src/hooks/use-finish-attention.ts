import { useEffect, useRef } from "react";
import { getCurrentWindow, UserAttentionType } from "@tauri-apps/api/window";
import { commands, type Job_Serialize } from "@/bindings";
import { messageOf, unwrap } from "@/lib/backend";
import { anyActive, jobsEnded } from "@/lib/finish-attention";

/**
 * When the last job ends while Muxo is in the background, its taskbar button asks for attention
 * (W10, D210): on Windows it flashes until the window is brought up. Off in Settings › Power.
 * Not a desktop notification: that would need a new plugin.
 */
export function useFinishAttention(
  /** Null until the first snapshot has come. */
  jobs: Job_Serialize[] | null,
) {
  const before = useRef<boolean | null>(null);
  useEffect(() => {
    if (jobs === null) return;
    const ended = jobsEnded(before.current, jobs);
    before.current = anyActive(jobs);
    if (!ended || document.hasFocus()) return;
    unwrap(() => commands.finishAttention(), "The setting for the end of the jobs could not be read")
      .then((on) => (on ? getCurrentWindow().requestUserAttention(UserAttentionType.Informational) : undefined))
      .catch((e: unknown) => console.warn(messageOf(e)));
  }, [jobs]);
}
