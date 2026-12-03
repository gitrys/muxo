import { useEffect, useState } from "react";
import { commands, type FileNamePreview, type FileNaming_Serialize } from "@/bindings";
import { useBackendValue } from "./use-backend-value";

/**
 * Settings › File names (D127): the saved settings, the defaults for Reset, and saving (the
 * backend checks the templates). `save` resolves to true when taken.
 */
export function useFileNaming() {
  const saved = useBackendValue(commands.fileNaming, "The file name settings");
  const defaults = useBackendValue(commands.defaultFileNaming, "The default file name settings");
  return {
    saved: saved.value,
    defaults: defaults.value,
    error: saved.error ?? defaults.error,
    busy: saved.busy,
    save: (naming: FileNaming_Serialize) => saved.save(() => commands.setFileNaming(naming)),
  };
}

/**
 * The example names for `naming` as typed, asked from the backend so they are made like the
 * remux makes them (`output_name::preview`). While a new answer is asked the last rows stay, so
 * the list does not collapse while typing; an answer for older settings is dropped. A template
 * that is not right gives its message instead.
 */
export function useFileNamePreview(naming: FileNaming_Serialize | null) {
  const key = naming === null ? null : JSON.stringify(naming);
  const [answer, setAnswer] = useState<{ key: string; rows: FileNamePreview[] } | null>(null);
  const [error, setError] = useState<{ key: string; message: string } | null>(null);

  useEffect(() => {
    if (key === null) return;
    let active = true;
    commands
      .previewFileNames(JSON.parse(key) as FileNaming_Serialize)
      .then((result) => {
        if (!active) return;
        if (result.status === "ok") {
          setAnswer({ key, rows: result.data });
          setError(null);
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
    rows: answer?.rows ?? null,
    error: error !== null && error.key === key ? error.message : null,
  };
}
