import { useEffect, useState } from "react";
import { commands, type NamePreview_Serialize, type Naming } from "@/bindings";

/** How many answers are kept: the saved rules' and the last ones typed. */
const KEPT_ANSWERS = 20;

/**
 * Answers already given, by naming (as JSON). The preview of the saved rules is fetched ahead
 * (`prefetchNamePreview`), so the page "Track names" opens complete and nothing below the preview
 * moves, also when a link opens the page at a section (D54).
 */
const answers = new Map<string, NamePreview_Serialize[]>();

function remember(key: string, rows: NamePreview_Serialize[]) {
  answers.delete(key);
  answers.set(key, rows);
  if (answers.size > KEPT_ANSWERS) {
    const oldest = answers.keys().next();
    if (!oldest.done) answers.delete(oldest.value);
  }
}

/** The kept answer for `naming`, if it was asked before. */
export function cachedNamePreview(naming: Naming): NamePreview_Serialize[] | null {
  return answers.get(JSON.stringify(naming)) ?? null;
}

/**
 * Asks for the preview of `naming` ahead and keeps the answer, e.g. for the saved rules at start
 * and after saving. A failure is not shown here: the page asks again and shows it there.
 */
export async function prefetchNamePreview(naming: Naming): Promise<void> {
  const key = JSON.stringify(naming);
  if (answers.has(key)) return;
  try {
    const result = await commands.previewTrackNames(naming);
    if (result.status === "ok") remember(key, result.data);
  } catch {
    // Left to the page, which asks again.
  }
}

/**
 * The names the draft's naming rules give the tracks of an example file, asked from the backend
 * so they are made like every proposal (`proposal::preview_track_names`). A kept answer shows at
 * once; while a new one is asked, the last rows stay ("stale while revalidate"), so the list does
 * not collapse while typing. `null` only before the very first answer; an answer for older rules
 * is dropped.
 */
export function useNamePreview(naming: Naming) {
  const key = JSON.stringify(naming);
  // The last answer this page got, shown while a newer one is asked.
  const [last, setLast] = useState<NamePreview_Serialize[] | null>(null);
  const [error, setError] = useState<{ key: string; message: string } | null>(null);
  const kept = answers.get(key) ?? null;

  useEffect(() => {
    if (answers.has(key)) return;
    let active = true;
    commands
      .previewTrackNames(JSON.parse(key) as Naming)
      .then((result) => {
        if (!active) return;
        if (result.status === "ok") {
          remember(key, result.data);
          setLast(result.data);
        } else {
          setError({ key, message: result.error.message });
        }
      })
      .catch((e: unknown) => {
        if (active) setError({ key, message: `The preview could not be made: ${String(e)}` });
      });
    return () => {
      active = false;
    };
  }, [key]);

  return {
    rows: kept ?? last,
    // A failure belongs to the rules it was asked for; a kept answer for them wins.
    error: kept === null && error?.key === key ? error.message : null,
  };
}
