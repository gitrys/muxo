import { useEffect, useRef, useState } from "react";
import { commands } from "@/bindings";
import { createRequestGate } from "@/lib/folder-sidebar";
import { showToast } from "@/lib/toasts";

type Named = { path: string; name: string };

const NONE: ReadonlyMap<string, string> = new Map();

/**
 * Which file of the list each subtitle of the sidebar surely belongs to (D44): subtitle path →
 * file path. The backend matches the names (`suggest_videos`); a subtitle that fits several files
 * or none has no entry. Asked again when the folder or the list changes; the newest answer wins.
 */
export function useSubtitleSuggestions(subtitles: Named[], files: Named[]): ReadonlyMap<string, string> {
  // The lists come new on every render; their content decides whether to ask again.
  const key = JSON.stringify([subtitles, files]);
  const [answer, setAnswer] = useState<{ key: string; matches: ReadonlyMap<string, string> }>({ key: "", matches: NONE });
  const gate = useRef(createRequestGate());
  const empty = subtitles.length === 0 || files.length === 0;

  useEffect(() => {
    if (empty) return;
    const [subs, videos] = JSON.parse(key) as [Named[], Named[]];
    const request = gate.current.next();
    void commands
      .suggestVideos(
        subs.map((s) => s.name),
        videos.map((v) => v.name),
      )
      .then((result) => {
        if (!gate.current.isCurrent(request)) return;
        const matches = new Map<string, string>();
        if (result.status === "ok") {
          result.data.forEach((index, i) => {
            if (index !== null && videos[index]) matches.set(subs[i].path, videos[index].path);
          });
        } else {
          // The sidebar works on without suggestions; the reason is said, not swallowed.
          showToast(`Matching subtitles to files failed: ${result.error.message}`, "warning");
        }
        setAnswer({ key, matches });
      });
  }, [key, empty]);

  return !empty && answer.key === key ? answer.matches : NONE;
}
