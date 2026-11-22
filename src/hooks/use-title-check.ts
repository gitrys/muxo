import { useEffect, useState } from "react";
import { commands, type Keywords, type TitleKind } from "@/bindings";

/**
 * What the rules make of a subtitle title, asked from the backend so it is the same rule as in
 * proposals (`proposal::explain_subtitle_title`). Uses the draft's keywords, so the effect shows
 * before saving. `null` while the title is empty or the answer is pending.
 */
export function useTitleCheck(title: string, keywords: Keywords) {
  const [result, setResult] = useState<{ asked: string; kind: TitleKind } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const key = JSON.stringify(keywords);

  useEffect(() => {
    if (title.trim() === "") return;
    let active = true;
    commands
      .explainSubtitleTitle(title, JSON.parse(key) as Keywords)
      .then((answer) => {
        if (!active) return;
        if (answer.status === "ok") {
          setResult({ asked: `${title}\n${key}`, kind: answer.data });
          setError(null);
        } else {
          setError(answer.error.message);
        }
      })
      .catch((e: unknown) => {
        if (active) setError(`The title could not be checked: ${String(e)}`);
      });
    return () => {
      active = false;
    };
  }, [title, key]);

  // An answer for an older title or older keywords is not shown.
  const current = title.trim() !== "" && result?.asked === `${title}\n${key}` ? result.kind : null;
  return { result: current, error: title.trim() === "" ? null : error };
}
