import { useCallback, useEffect, useRef, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { commands, type ToolPackage, type ToolsStatus_Serialize, type ToolUpdate_Serialize } from "@/bindings";

/**
 * Status of the external tools (MKVToolNix, ffmpeg) as the backend reports it. Checked once on
 * start and again on request; each check runs the programs, so it takes a moment.
 */
export function useTools() {
  const [status, setStatus] = useState<ToolsStatus_Serialize | null>(null);
  const [checking, setChecking] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const mounted = useRef(false);

  // Asks the backend; state changes only in the callbacks, after the check has finished.
  const request = useCallback(
    (isActive: () => boolean) =>
      commands
        .toolStatus()
        .then((result) => {
          if (!isActive()) return;
          if (result.status === "ok") {
            setStatus(result.data);
            setError(null);
          } else {
            setError(result.error.message);
          }
        })
        .catch((e: unknown) => {
          // Rejects outside the Tauri window (e.g. plain `npm run dev` in a browser).
          if (isActive()) setError(`The tools could not be checked: ${String(e)}`);
        })
        .finally(() => {
          if (isActive()) setChecking(false);
        }),
    [],
  );

  useEffect(() => {
    mounted.current = true;
    void request(() => mounted.current);
    return () => {
      mounted.current = false;
    };
  }, [request]);

  const check = useCallback(() => {
    setChecking(true);
    void request(() => mounted.current);
  }, [request]);

  const missing =
    status?.packages
      // Optional packages (alass, D67) are no missing tools.
      .filter((pkg) => !pkg.ready && !pkg.optional)
      .map((pkg) => ({
        name: pkg.displayName,
        programs: pkg.programs.filter((p) => p.state.kind !== "found").map((p) => p.name),
      })) ?? [];
  const hasWarning = status?.packages.some((pkg) => pkg.warning !== null) ?? false;

  // Folders chosen under Settings › Tools (D30). The backend checks the folder and answers with
  // the tools checked anew.
  const [folderError, setFolderError] = useState<{ package: ToolPackage; message: string } | null>(null);
  const [savingFolder, setSavingFolder] = useState<ToolPackage | null>(null);

  const setFolder = useCallback(async (pkg: ToolPackage, folder: string | null) => {
    setFolderError(null);
    setSavingFolder(pkg);
    try {
      const result = await commands.setToolFolder(pkg, folder);
      if (result.status === "ok") setStatus(result.data);
      else setFolderError({ package: pkg, message: result.error.message });
    } catch (e: unknown) {
      setFolderError({ package: pkg, message: `The folder could not be set: ${String(e)}` });
    } finally {
      setSavingFolder(null);
    }
  }, []);

  const chooseFolder = useCallback(
    async (pkg: ToolPackage, displayName: string) => {
      setFolderError(null);
      let picked: string | string[] | null;
      try {
        picked = await open({ directory: true, multiple: false, title: `Folder with the ${displayName} programs` });
      } catch (e: unknown) {
        setFolderError({ package: pkg, message: `The dialog could not be opened: ${String(e)}` });
        return;
      }
      if (picked === null || Array.isArray(picked)) return;
      await setFolder(pkg, picked);
    },
    [setFolder],
  );

  const searchAutomatically = useCallback((pkg: ToolPackage) => setFolder(pkg, null), [setFolder]);

  // Updates (D67): looked up only on request, since it goes to the internet.
  const [updates, setUpdates] = useState<ToolUpdate_Serialize[] | null>(null);
  const [checkingUpdates, setCheckingUpdates] = useState(false);
  const [updateError, setUpdateError] = useState<string | null>(null);
  const checkUpdates = useCallback(async () => {
    setUpdateError(null);
    setCheckingUpdates(true);
    try {
      const result = await commands.checkToolUpdates();
      if (result.status === "ok") {
        // The tools come back with the updates now pending (D84).
        setUpdates(result.data.updates);
        setStatus(result.data.status);
      } else setUpdateError(result.error.message);
    } catch (e: unknown) {
      setUpdateError(`Looking for updates failed: ${String(e)}`);
    } finally {
      setCheckingUpdates(false);
    }
  }, []);

  return {
    status,
    checking,
    error,
    missing,
    hasWarning,
    check,
    folderError,
    savingFolder,
    chooseFolder,
    searchAutomatically,
    updates,
    checkingUpdates,
    updateError,
    checkUpdates,
  };
}
