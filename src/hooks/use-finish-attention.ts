import { useEffect, useRef } from "react";
import { getCurrentWindow, UserAttentionType } from "@tauri-apps/api/window";
import { isPermissionGranted, requestPermission, sendNotification } from "@tauri-apps/plugin-notification";
import { commands, type Job_Serialize } from "@/bindings";
import { messageOf, unwrap } from "@/lib/backend";
import { activeIds, anyActive, endText, jobsEnded } from "@/lib/finish-attention";

/** Shows the desktop notification, asking the system for permission the first time (D213). */
async function notify(title: string, body: string) {
  const granted = (await isPermissionGranted()) || (await requestPermission()) === "granted";
  if (granted) sendNotification({ title, body });
}

/**
 * When the last job ends while Muxo is in the background (W10, D210, D213): a desktop
 * notification says how they ended, and the taskbar button asks for attention until the window
 * is brought up. Off in Settings › Power.
 */
export function useFinishAttention(
  /** Null until the first snapshot has come. */
  jobs: Job_Serialize[] | null,
) {
  const before = useRef<boolean | null>(null);
  // The jobs that waited or ran in this run, for the text of the notification.
  const seen = useRef<Set<number>>(new Set());
  useEffect(() => {
    if (jobs === null) return;
    const ended = jobsEnded(before.current, jobs);
    before.current = anyActive(jobs);
    for (const id of activeIds(jobs)) seen.current.add(id);
    if (!ended) return;
    const run = seen.current;
    seen.current = new Set();
    if (document.hasFocus()) return;
    const { title, body } = endText(run, jobs);
    unwrap(() => commands.finishAttention(), "The setting for the end of the jobs could not be read")
      .then(async (on) => {
        if (!on) return;
        await getCurrentWindow().requestUserAttention(UserAttentionType.Informational);
        await notify(title, body);
      })
      .catch((e: unknown) => console.warn(messageOf(e)));
  }, [jobs]);
}
