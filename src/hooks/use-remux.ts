import { useCallback, useEffect, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { commands } from "@/bindings";
import { describeQuickEditStarted, describeRemuxStarted } from "@/lib/remux-jobs";

/**
 * The remux from the window's side (D27): the output folder, starting the remux of files and
 * showing a result in the file manager. Progress, cancel and retry come with the jobs; the
 * "remuxed" state with the file list.
 */
export function useRemux() {
  const [outputDir, setOutputDir] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    commands
      .outputDir()
      .then((result) => {
        if (!active) return;
        if (result.status === "ok") setOutputDir(result.data);
        else setError(result.error.message);
      })
      .catch((e: unknown) => {
        if (active) setError(`The output folder could not be read: ${String(e)}`);
      });
    return () => {
      active = false;
    };
  }, []);

  /** Asks for the output folder and saves it. Resolves to the folder, or `null` if none was chosen. */
  const chooseOutputDir = useCallback(async (): Promise<string | null> => {
    setError(null);
    let picked: string | string[] | null;
    try {
      picked = await open({ directory: true, multiple: false, title: "Output folder for remuxed files" });
    } catch (e: unknown) {
      setError(`The dialog could not be opened: ${String(e)}`);
      return null;
    }
    if (picked === null || Array.isArray(picked)) return null;
    try {
      const result = await commands.setOutputDir(picked);
      if (result.status === "error") {
        setError(result.error.message);
        return null;
      }
      setOutputDir(result.data);
      return result.data;
    } catch (e: unknown) {
      setError(`The output folder could not be saved: ${String(e)}`);
      return null;
    }
  }, []);

  /** Remuxes the given files, or all ready ones (`null`). Without an output folder, asks first. */
  const remux = useCallback(
    async (paths: string[] | null) => {
      setError(null);
      setNotice(null);
      if (outputDir === null && (await chooseOutputDir()) === null) return;
      try {
        const result = await commands.remuxFiles(paths);
        if (result.status === "ok") setNotice(describeRemuxStarted(result.data));
        else setError(result.error.message);
      } catch (e: unknown) {
        setError(`The remux could not start: ${String(e)}`);
      }
    },
    [outputDir, chooseOutputDir],
  );

  /** Edits the given files in place with mkvpropedit (D28); asked for in the window first. */
  const quickEdit = useCallback(async (paths: string[]) => {
    setError(null);
    setNotice(null);
    try {
      const result = await commands.quickEditFiles(paths);
      if (result.status === "ok") setNotice(describeQuickEditStarted(result.data));
      else setError(result.error.message);
    } catch (e: unknown) {
      setError(`Editing in place could not start: ${String(e)}`);
    }
  }, []);

  const openOutputDir = useCallback(async () => {
    setError(null);
    try {
      const result = await commands.openOutputDir();
      if (result.status === "error") setError(result.error.message);
    } catch (e: unknown) {
      setError(`The output folder could not be opened: ${String(e)}`);
    }
  }, []);

  const revealRemuxed = useCallback(async (path: string) => {
    setError(null);
    try {
      const result = await commands.revealRemuxed(path);
      if (result.status === "error") setError(result.error.message);
    } catch (e: unknown) {
      setError(`The file manager could not be opened: ${String(e)}`);
    }
  }, []);

  return {
    outputDir,
    notice,
    error,
    dismissNotice: () => setNotice(null),
    chooseOutputDir,
    openOutputDir,
    quickEdit,
    remux,
    revealRemuxed,
  };
}
