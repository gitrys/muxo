import { useEffect, useRef, useState } from "react";
import { CircleAlert, FolderPlus, LoaderCircle, TriangleAlert, Wrench } from "lucide-react";
import { commands, type Job_Serialize } from "@/bindings";
import { FileList } from "@/components/file-list";
import { ToolsPanel } from "@/components/tools-panel";
import { TrackTable } from "@/components/track-table";
import { Button } from "@/components/ui/button";
import { useJobs } from "@/hooks/use-jobs";
import { useLibrary } from "@/hooks/use-library";
import { useTools } from "@/hooks/use-tools";
import { cn } from "@/lib/utils";

/**
 * Main window, first stage: file list and track table (setup step 12, feasibility test).
 * The footer shows measurements for the test; they stay until the test is decided.
 */
export default function App() {
  const { files, error, analysisMs, addFolder } = useLibrary();
  const tools = useTools();
  const jobs = useJobs();
  useRecheckAfterInstall(jobs.jobs, tools.check);
  const [view, setView] = useState<"files" | "tools">("files");
  const [selectedPath, setSelectedPath] = useState<string | null>(null);
  const [renderMs, setRenderMs] = useState<number | null>(null);
  const version = useAppVersion();

  const selected = files.find((file) => file.path === selectedPath) ?? null;
  const trackCount = files.reduce(
    (sum, file) => sum + (file.status.status === "ready" ? file.status.tracks.length : 0),
    0,
  );

  function selectFile(path: string) {
    // Time until the next frame is painted with the new table (two frames: commit, then paint).
    const start = performance.now();
    setView("files");
    setSelectedPath(path);
    requestAnimationFrame(() => requestAnimationFrame(() => setRenderMs(performance.now() - start)));
  }

  return (
    <div className="flex h-screen flex-col">
      <header className="flex items-center gap-3 border-b bg-card px-4 py-2.5">
        <h1 className="text-base font-bold leading-tight">Muxo</h1>
        {version && <span className="text-xs text-muted-foreground tabular-nums">{version}</span>}
        <div className="ml-auto flex items-center gap-2">
          <Button
            size="sm"
            variant="ghost"
            aria-pressed={view === "tools"}
            onClick={() => setView(view === "tools" ? "files" : "tools")}
            className={cn(view === "tools" && "bg-accent")}
          >
            <ToolsIcon checking={tools.checking && tools.status === null} missing={tools.missing.length > 0} warning={tools.hasWarning} />
            {tools.missing.length > 0 ? "Tools missing" : "Tools"}
          </Button>
          <Button size="sm" onClick={() => void addFolder()}>
            <FolderPlus aria-hidden />
            Add folder
          </Button>
        </div>
      </header>

      {jobs.error && (
        <div
          role="alert"
          className="mx-4 mt-3 flex items-start gap-2.5 rounded-lg border border-destructive bg-destructive/10 px-3 py-2 text-sm"
        >
          <CircleAlert className="mt-0.5 h-4 w-4 shrink-0 text-destructive" aria-hidden />
          <span className="flex flex-col gap-0.5">
            <span className="font-semibold">Jobs are unavailable</span>
            <span className="select-text text-muted-foreground">{jobs.error}</span>
          </span>
        </div>
      )}

      {tools.missing.length > 0 && view !== "tools" && (
        <div
          role="status"
          className="mx-4 mt-3 flex items-center gap-2.5 rounded-lg border border-warning bg-warning/10 px-3 py-2 text-sm"
        >
          <TriangleAlert className="h-4 w-4 shrink-0 text-warning" aria-hidden />
          <span>
            Missing tools:{" "}
            {tools.missing.map((pkg) => `${pkg.name} (${pkg.programs.join(", ")})`).join("; ")}. Files
            cannot be analysed or changed completely without them.
          </span>
          <Button size="sm" variant="outline" className="ml-auto shrink-0" onClick={() => setView("tools")}>
            Show tools
          </Button>
        </div>
      )}

      {error && (
        <div
          role="alert"
          className="mx-4 mt-3 flex items-center gap-2.5 rounded-lg border border-destructive bg-destructive/10 px-3 py-2 text-sm"
        >
          <CircleAlert className="h-4 w-4 shrink-0 text-destructive" aria-hidden />
          <span className="select-text">{error}</span>
        </div>
      )}

      <div className="flex min-h-0 flex-1">
        <aside className="w-80 shrink-0 overflow-y-auto border-r" aria-label="File list">
          <FileList files={files} selectedPath={selectedPath} onSelect={selectFile} />
        </aside>
        <main className="min-w-0 flex-1 overflow-auto" aria-label={view === "tools" ? "Tools" : "File details"}>
          {view === "tools" ? (
            <ToolsPanel
              status={tools.status}
              checking={tools.checking}
              error={tools.error}
              onCheck={() => void tools.check()}
              jobs={jobs.jobs}
              actionError={jobs.actionError}
              onInstall={(pkg) => void jobs.installTool(pkg)}
              onCancel={(id) => void jobs.cancelJob(id)}
              onRetry={(id) => void jobs.retryJob(id)}
            />
          ) : (
            <FileDetails file={selected} />
          )}
        </main>
      </div>

      <footer className="flex items-center gap-3 border-t px-3 py-2 text-xs text-muted-foreground tabular-nums">
        <span>{files.length} files</span>
        <span aria-hidden>·</span>
        <span>{trackCount} tracks</span>
        <span aria-hidden>·</span>
        <span>Analysis: {analysisMs === null ? "–" : `${Math.round(analysisMs)} ms`}</span>
        <span aria-hidden>·</span>
        <span>Table shown after: {renderMs === null ? "–" : `${Math.round(renderMs)} ms`}</span>
      </footer>
    </div>
  );
}

function FileDetails({ file }: { file: ReturnType<typeof useLibrary>["files"][number] | null }) {
  if (!file) {
    return (
      <p className="flex flex-col items-center gap-2 px-4 py-10 text-center text-sm text-muted-foreground">
        Select a file to see its tracks.
      </p>
    );
  }
  switch (file.status.status) {
    case "pending":
      return (
        <p className="flex items-center gap-2 px-4 py-10 text-sm text-muted-foreground">
          <LoaderCircle className="h-4 w-4 animate-spin text-primary" aria-hidden />
          Analysing {file.name}…
        </p>
      );
    case "failed":
      return (
        <div
          role="alert"
          className="m-4 flex items-start gap-2.5 rounded-lg border border-destructive bg-destructive/10 px-3 py-2 text-sm"
        >
          <CircleAlert className="mt-0.5 h-4 w-4 shrink-0 text-destructive" aria-hidden />
          <span className="flex flex-col gap-0.5">
            <span className="font-semibold">{file.name} could not be analysed</span>
            <span className="select-text text-muted-foreground">{file.status.error.message}</span>
          </span>
        </div>
      );
    case "ready":
      return <TrackTable fileName={file.name} tracks={file.status.tracks} />;
  }
}

/** Checks the tools again whenever a tool installation job newly succeeds. */
function useRecheckAfterInstall(jobs: Job_Serialize[], check: () => void) {
  const succeeded = jobs
    .filter((job) => job.kind === "tool-install" && job.state === "succeeded")
    .map((job) => job.id);
  const key = succeeded.join(",");
  const seen = useRef<Set<number>>(new Set());

  useEffect(() => {
    const ids = key === "" ? [] : key.split(",").map(Number);
    const fresh = ids.some((id) => !seen.current.has(id));
    seen.current = new Set(ids);
    if (fresh) check();
  }, [key, check]);
}

/** Tool state at a glance; the button text says the same in words. */
function ToolsIcon({ checking, missing, warning }: { checking: boolean; missing: boolean; warning: boolean }) {
  if (checking) return <LoaderCircle className="animate-spin" aria-hidden />;
  if (missing) return <CircleAlert className="text-destructive" aria-hidden />;
  if (warning) return <TriangleAlert className="text-warning" aria-hidden />;
  return <Wrench aria-hidden />;
}

function useAppVersion(): string | null {
  const [version, setVersion] = useState<string | null>(null);
  useEffect(() => {
    let active = true;
    commands
      .appInfo()
      .then((result) => {
        if (active && result.status === "ok") setVersion(result.data.version);
      })
      // The version is only informative; the file list reports a missing backend itself.
      .catch(() => {});
    return () => {
      active = false;
    };
  }, []);
  return version;
}
