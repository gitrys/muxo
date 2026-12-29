import { useCallback, useEffect, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { commands, type RemuxStarted } from "@/bindings";
import { describeQuickEditStarted, describeRemuxStarted, outputDirDialogStart } from "@/lib/remux-jobs";
import { shortMessage } from "@/lib/short-list";
import { showToast, type ToastTone } from "@/lib/toasts";

/** A warning when a file was skipped or none started: it stays until closed (D33). */
function startedTone(result: RemuxStarted): ToastTone {
  return result.queued === 0 || result.skipped.length > 0 ? "warning" : "info";
}

/**
 * The remux from the window's side (D27): the output folder, starting the remux of files and
 * showing a result in the file manager. Progress, cancel and retry come with the jobs; the
 * "remuxed" state with the file list.
 */
export function useRemux() {
  const [outputDir, setOutputDir] = useState<string | null>(null);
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

  /**
   * Asks for the output folder and saves it. Resolves to the folder, or `null` if none was chosen.
   * The dialog starts in the folder chosen so far, else next to `nearFile` (#8). Not in a folder
   * whose server does not answer (D112): Windows would try to open it before showing the dialog.
   */
  const chooseOutputDir = useCallback(async (nearFile: string | null = null): Promise<string | null> => {
    setError(null);
    let startInOutputDir = outputDir !== null;
    if (startInOutputDir) {
      try {
        const reachable = await commands.outputDirReachable();
        if (reachable.status === "error") setError(reachable.error.message);
        startInOutputDir = reachable.status === "ok" && reachable.data;
      } catch (e: unknown) {
        setError(`The output folder could not be checked: ${String(e)}`);
        startInOutputDir = false;
      }
    }
    let picked: string | string[] | null;
    try {
      picked = await open({
        directory: true,
        multiple: false,
        title: "Output folder for remuxed files",
        defaultPath: outputDirDialogStart(startInOutputDir ? outputDir : null, nearFile),
      });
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
      // A failed check of the old folder no longer matters once a new one is saved.
      setError(null);
      setOutputDir(result.data);
      return result.data;
    } catch (e: unknown) {
      setError(`The output folder could not be saved: ${String(e)}`);
      return null;
    }
  }, [outputDir]);

  /** True once an output folder is set; without one, asks for it first (next to `nearFile`). */
  const ensureOutputDir = useCallback(
    async (nearFile: string | null): Promise<boolean> => outputDir !== null || (await chooseOutputDir(nearFile)) !== null,
    [outputDir, chooseOutputDir],
  );

  /** Remuxes the given files, or all ready ones (`null`). Without an output folder, asks first. */
  const remux = useCallback(
    async (paths: string[] | null) => {
      setError(null);
      if (outputDir === null && (await chooseOutputDir(paths?.[0] ?? null)) === null) return;
      try {
        const result = await commands.remuxFiles(paths);
        if (result.status === "ok") showToast(shortMessage((join) => describeRemuxStarted(result.data, join)), startedTone(result.data));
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
    try {
      const result = await commands.quickEditFiles(paths);
      if (result.status === "ok") showToast(shortMessage((join) => describeQuickEditStarted(result.data, join)), startedTone(result.data));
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
    error,
    chooseOutputDir,
    ensureOutputDir,
    openOutputDir,
    quickEdit,
    remux,
    revealRemuxed,
  };
}
