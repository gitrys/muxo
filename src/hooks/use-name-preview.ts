import { useEffect, useState } from "react";
import { commands, type NamePreview_Serialize, type Naming } from "@/bindings";

/**
 * The names the draft's naming rules give the tracks of an example file, asked from the backend
 * so they are made like every proposal (`proposal::preview_track_names`). `null` until the first
 * answer; an answer for older rules is not shown.
 */
export function useNamePreview(naming: Naming) {
  const [answer, setAnswer] = useState<{ asked: string; rows: NamePreview_Serialize[] } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const key = JSON.stringify(naming);

  useEffect(() => {
    let active = true;
    commands
      .previewTrackNames(JSON.parse(key) as Naming)
      .then((result) => {
        if (!active) return;
        if (result.status === "ok") {
          setAnswer({ asked: key, rows: result.data });
          setError(null);
        } else {
          setError(result.error.message);
        }
      })
      .catch((e: unknown) => {
        if (active) setError(`The preview could not be made: ${String(e)}`);
      });
    return () => {
      active = false;
    };
  }, [key]);

  return { rows: answer?.asked === key ? answer.rows : null, error };
}
