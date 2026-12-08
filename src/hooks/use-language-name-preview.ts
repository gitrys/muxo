import { useEffect, useState } from "react";
import { commands, type LanguageNamePreview, type Naming } from "@/bindings";

/**
 * The language codes with a region or script of the analysed files in the list, each with the
 * name the draft's naming gives it, asked from the backend (`proposal::preview_language_names`,
 * D179). While a new answer is asked, the last rows stay, so the table does not collapse while
 * typing. `null` only before the first answer; an answer for older rules is dropped.
 */
export function useLanguageNamePreview(naming: Naming) {
  const key = JSON.stringify(naming);
  const [answer, setAnswer] = useState<{ key: string; rows: LanguageNamePreview[] } | null>(null);
  const [error, setError] = useState<{ key: string; message: string } | null>(null);

  useEffect(() => {
    let active = true;
    commands
      .previewLanguageNames(JSON.parse(key) as Naming)
      .then((result) => {
        if (!active) return;
        if (result.status === "ok") setAnswer({ key, rows: result.data });
        else setError({ key, message: result.error.message });
      })
      .catch((e: unknown) => {
        if (active) setError({ key, message: `The preview could not be made: ${String(e)}` });
      });
    return () => {
      active = false;
    };
  }, [key]);

  return {
    rows: answer?.rows ?? null,
    error: answer?.key !== key && error?.key === key ? error.message : null,
  };
}
