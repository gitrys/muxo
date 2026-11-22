import type { ReactNode } from "react";
import { CircleAlert, CircleCheck, Clock, FolderOpen, LoaderCircle, RotateCcw, Shuffle, TriangleAlert, X } from "lucide-react";
import type { Job_Serialize } from "@/bindings";
import { Button } from "@/components/ui/button";
import { remuxBatch, type FileRemux } from "@/lib/remux-jobs";
import { cn } from "@/lib/utils";

function ProgressBar({ value, label }: { value: number | null; label: string }) {
  const percent = value === null ? null : Math.round(value * 100);
  return (
    <div
      role="progressbar"
      aria-label={label}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={percent ?? undefined}
      className="h-1.5 overflow-hidden rounded-pill bg-muted"
    >
      <div
        className={cn("h-full bg-primary transition-[width]", percent === null && "w-1/3 animate-pulse")}
        style={percent === null ? undefined : { width: `${percent}%` }}
      />
    </div>
  );
}

/** The remux jobs running now, as one batch: "Remuxing 2 of 5 files", with "Cancel all". */
export function RemuxBanner({ jobs, onCancel }: { jobs: Job_Serialize[]; onCancel: (id: number) => void }) {
  const batch = remuxBatch(jobs);
  if (batch === null) return null;
  const current = Math.min(batch.ended + 1, batch.total);
  return (
    <div className="mx-4 mt-3 flex flex-col gap-1.5 rounded-lg border px-3 py-2" aria-live="polite">
      <div className="flex items-center gap-2 text-sm">
        <LoaderCircle className="h-4 w-4 shrink-0 animate-spin text-primary" aria-hidden />
        <span className="font-medium tabular-nums">
          Remuxing {current} of {batch.total} {batch.total === 1 ? "file" : "files"}
        </span>
        <span className="min-w-0 truncate text-muted-foreground tabular-nums">
          {batch.running?.message ?? "Waiting…"}
        </span>
        <Button
          size="sm"
          variant="outline"
          className="ml-auto shrink-0"
          onClick={() => batch.active.forEach((id) => onCancel(id))}
        >
          <X aria-hidden />
          Cancel all
        </Button>
      </div>
      <ProgressBar value={batch.progress} label="Remux progress" />
    </div>
  );
}

/**
 * The bar at the bottom of Main: the output folder with "Change…", the remux button, and the
 * measurements of the feasibility test (D14) on the left.
 */
export function RemuxBar({
  outputDir,
  count,
  reviewCount,
  selected,
  measurements,
  onChooseOutputDir,
  onOpenOutputDir,
  onRemux,
}: {
  outputDir: string | null;
  /** Files the button remuxes: the selected ones, or all ready ones. */
  count: number;
  /** Of those, the files with a kept track without a language (Inventar 6.6). */
  reviewCount: number;
  selected: boolean;
  measurements: ReactNode;
  onChooseOutputDir: () => void;
  onOpenOutputDir: () => void;
  onRemux: () => void;
}) {
  return (
    <footer className="flex items-center gap-3 border-t px-3 py-2 text-xs text-muted-foreground">
      <span className="flex items-center gap-3 tabular-nums">{measurements}</span>
      <span className="ml-auto flex min-w-0 items-center gap-1.5">
        <span className="shrink-0">Output folder:</span>
        {outputDir === null ? (
          <span className="italic">not chosen</span>
        ) : (
          <span className="min-w-0 truncate select-text text-foreground" title={outputDir}>
            {outputDir}
          </span>
        )}
        <Button
          size="sm"
          variant="ghost"
          className="h-7 shrink-0 px-2 text-xs"
          disabled={outputDir === null}
          onClick={onOpenOutputDir}
          aria-label="Open the output folder"
        >
          <FolderOpen aria-hidden />
          Open
        </Button>
        <Button size="sm" variant="ghost" className="h-7 shrink-0 px-2 text-xs" onClick={onChooseOutputDir}>
          Change…
        </Button>
      </span>
      {reviewCount > 0 && (
        <span
          className="flex shrink-0 items-center gap-1 text-warning tabular-nums"
          title="These files keep a track without a language; they are remuxed with it as undetermined. Set the language in the track table if you know it."
        >
          <TriangleAlert className="h-3.5 w-3.5" aria-hidden />
          {reviewCount} need{reviewCount === 1 ? "s" : ""} review
        </span>
      )}
      <Button size="sm" className="shrink-0" disabled={count === 0} onClick={onRemux}>
        <Shuffle aria-hidden />
        {count === 0
          ? "Nothing to remux"
          : `Remux ${count} ${selected ? "selected" : "ready"}`}
      </Button>
    </footer>
  );
}

/** One line in the file list: where the file stands with its remux. */
export function RemuxStateLine({ remux }: { remux: Exclude<FileRemux, null> }) {
  switch (remux.kind) {
    case "waiting":
      return (
        <span className="flex items-center gap-1.5 text-xs text-muted-foreground">
          <Clock className="h-3.5 w-3.5 shrink-0" aria-hidden />
          Waiting to remux
        </span>
      );
    case "running": {
      const percent = remux.job.progress === null ? null : Math.round(remux.job.progress * 100);
      return (
        <span className="flex items-center gap-1.5 text-xs text-muted-foreground tabular-nums">
          <LoaderCircle className="h-3.5 w-3.5 shrink-0 animate-spin text-primary" aria-hidden />
          Remuxing{percent === null ? "…" : ` ${percent} %`}
        </span>
      );
    }
    case "failed":
      return (
        <span className="flex items-center gap-1.5 text-xs text-destructive" title={remux.job.error ?? undefined}>
          <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
          Remux failed
        </span>
      );
    case "done":
      return (
        <span className="flex items-center gap-1.5 text-xs text-success" title={remux.remuxed.output}>
          <CircleCheck className="h-3.5 w-3.5 shrink-0" aria-hidden />
          Done
          {remux.remuxed.warnings !== null && <span className="text-warning">· with warnings</span>}
        </span>
      );
  }
}

function formatTime(ms: number | null): string {
  return ms === null ? "" : new Date(ms).toLocaleString();
}

/** The remux of the file shown in the details: progress with Cancel, the result, or the error with Retry. */
export function FileRemuxNotice({
  remux,
  onCancel,
  onRetry,
  onReveal,
}: {
  remux: FileRemux;
  onCancel: (id: number) => void;
  onRetry: (id: number) => void;
  onReveal: () => void;
}) {
  if (remux === null) return null;
  switch (remux.kind) {
    case "waiting":
    case "running":
      return (
        <div className="mx-4 mt-3 flex flex-col gap-1.5 rounded-lg border px-3 py-2" aria-live="polite">
          <div className="flex items-center gap-2 text-sm">
            {remux.kind === "running" ? (
              <LoaderCircle className="h-4 w-4 shrink-0 animate-spin text-primary" aria-hidden />
            ) : (
              <Clock className="h-4 w-4 shrink-0 text-muted-foreground" aria-hidden />
            )}
            <span className="font-medium">{remux.kind === "running" ? "Remuxing" : "Waiting to remux"}</span>
            <span className="text-muted-foreground">Changes to the tracks are locked until it ends.</span>
            <Button size="sm" variant="outline" className="ml-auto shrink-0" onClick={() => onCancel(remux.job.id)}>
              <X aria-hidden />
              Cancel
            </Button>
          </div>
          {remux.kind === "running" && <ProgressBar value={remux.job.progress} label="Remux progress of this file" />}
        </div>
      );
    case "failed":
      return (
        <div
          role="alert"
          className="mx-4 mt-3 flex items-start gap-2.5 rounded-lg border border-destructive bg-destructive/10 px-3 py-2 text-sm"
        >
          <CircleAlert className="mt-0.5 h-4 w-4 shrink-0 text-destructive" aria-hidden />
          <span className="flex min-w-0 flex-col gap-0.5">
            <span className="font-semibold">
              {remux.job.state === "interrupted" ? "The remux was interrupted" : "The remux failed"}
            </span>
            {remux.job.error && <span className="select-text break-words text-muted-foreground">{remux.job.error}</span>}
          </span>
          <Button size="sm" variant="outline" className="ml-auto shrink-0" onClick={() => onRetry(remux.job.id)}>
            <RotateCcw aria-hidden />
            Retry
          </Button>
        </div>
      );
    case "done":
      return (
        <div role="status" className="mx-4 mt-3 flex items-start gap-2.5 rounded-lg border bg-card px-3 py-2 text-sm">
          {remux.remuxed.warnings === null ? (
            <CircleCheck className="mt-0.5 h-4 w-4 shrink-0 text-success" aria-hidden />
          ) : (
            <TriangleAlert className="mt-0.5 h-4 w-4 shrink-0 text-warning" aria-hidden />
          )}
          <span className="flex min-w-0 flex-col gap-0.5">
            <span>
              <span className="font-semibold">Done:</span> remuxed to{" "}
              <span className="select-text break-all">{remux.remuxed.output}</span>
              <span className="text-muted-foreground"> · {formatTime(remux.remuxed.atMs)}</span>
            </span>
            {remux.remuxed.warnings !== null && (
              <span className="select-text break-words text-muted-foreground">
                mkvmerge warnings: {remux.remuxed.warnings}
              </span>
            )}
            <span className="text-xs text-muted-foreground">
              A change to the tracks takes the file out of “Done”, so it can be remuxed again.
            </span>
          </span>
          <Button size="sm" variant="outline" className="ml-auto shrink-0" onClick={onReveal}>
            <FolderOpen aria-hidden />
            Show in folder
          </Button>
        </div>
      );
  }
}
