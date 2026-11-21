import { useEffect, useState } from "react";
import { commands, type AppInfo } from "@/bindings";

type InfoState =
  | { status: "loading" }
  | { status: "ready"; info: AppInfo }
  | { status: "error"; message: string };

/**
 * Scaffold check: shows name and version from the backend (command `app_info` via the generated
 * bindings) on the design tokens. Replaced by the real main window when the first area is ported.
 */
export default function App() {
  const [state, setState] = useState<InfoState>({ status: "loading" });

  useEffect(() => {
    let active = true;
    commands
      .appInfo()
      .then((result) => {
        if (!active) return;
        setState(
          result.status === "ok"
            ? { status: "ready", info: result.data }
            : { status: "error", message: result.error.message },
        );
      })
      .catch((error: unknown) => {
        // Rejects outside the Tauri window (e.g. plain `npm run dev` in a browser).
        if (active) setState({ status: "error", message: String(error) });
      });
    return () => {
      active = false;
    };
  }, []);

  return (
    <main className="flex min-h-screen items-center justify-center p-6">
      <section className="flex flex-col gap-1 rounded-lg border bg-card px-5 py-4" aria-live="polite">
        <h1 className="text-xl font-bold tracking-tight">Muxo</h1>
        {state.status === "loading" && <p className="text-sm text-muted-foreground">Loading…</p>}
        {state.status === "ready" && (
          <p className="text-sm text-muted-foreground">
            Version <span className="tabular-nums select-text">{state.info.version}</span>
          </p>
        )}
        {state.status === "error" && (
          <p className="text-sm text-destructive select-text">Backend not reachable: {state.message}</p>
        )}
      </section>
    </main>
  );
}
