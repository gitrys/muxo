import { useCallback, useEffect, useRef, useState } from "react";
import { commands, type ToolsStatus_Serialize } from "@/bindings";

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
      .filter((pkg) => !pkg.ready)
      .map((pkg) => ({
        name: pkg.displayName,
        programs: pkg.programs.filter((p) => p.state.kind !== "found").map((p) => p.name),
      })) ?? [];
  const hasWarning = status?.packages.some((pkg) => pkg.warning !== null) ?? false;

  return { status, checking, error, missing, hasWarning, check };
}
