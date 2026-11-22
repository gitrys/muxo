import { CircleAlert, Info, LoaderCircle, RotateCcw, X } from "lucide-react";
import type { Job_Serialize } from "@/bindings";
import { CopyButton } from "@/components/copy-button";
import { Button } from "@/components/ui/button";

/** Job kind of the TMDB lookup (core: tmdb::JOB_KIND, D29). */
export const TMDB_KIND = "tmdb-lookup";

/**
 * The newest TMDB lookup (D29): while it runs, its progress with Cancel; after a failure (key
 * rejected, TMDB not reachable), the reason with Retry. Nothing otherwise.
 */
export function TmdbStatus({
  jobs,
  onCancel,
  onRetry,
}: {
  jobs: Job_Serialize[];
  onCancel: (id: number) => void;
  onRetry: (id: number) => void;
}) {
  const job = jobs.find((j) => j.kind === TMDB_KIND);
  if (job === undefined) return null;
  if (job.state === "queued" || job.state === "running") {
    return (
      <div className="mx-4 mt-3 flex items-center gap-2 rounded-lg border px-3 py-2 text-sm" aria-live="polite">
        <LoaderCircle className="h-4 w-4 shrink-0 animate-spin text-primary" aria-hidden />
        <span className="font-medium">{job.title}</span>
        <span className="min-w-0 truncate text-muted-foreground tabular-nums">
          {job.state === "queued" ? "Waiting…" : (job.message ?? "Starting…")}
        </span>
        <Button size="sm" variant="outline" className="ml-auto shrink-0" onClick={() => onCancel(job.id)}>
          <X aria-hidden />
          Cancel
        </Button>
      </div>
    );
  }
  if (job.state !== "failed" && job.state !== "interrupted") return null;
  return (
    <div
      role="alert"
      className="mx-4 mt-3 flex items-start gap-2.5 rounded-lg border border-warning bg-warning/10 px-3 py-2 text-sm"
    >
      <CircleAlert className="mt-0.5 h-4 w-4 shrink-0 text-warning" aria-hidden />
      <span className="flex min-w-0 flex-col gap-0.5">
        <span className="font-semibold">TMDB lookup stopped; the remaining files keep the language from the file</span>
        {job.error && <span className="select-text break-words text-muted-foreground">{job.error}</span>}
      </span>
      <Button size="sm" variant="outline" className="ml-auto shrink-0" onClick={() => onRetry(job.id)}>
        <RotateCcw aria-hidden />
        Retry
      </Button>
      {job.error && <CopyButton text={job.error} />}
    </div>
  );
}

/** Without a TMDB key: what it would bring, with a way to the settings. Can be dismissed. */
export function TmdbKeyHint({ onOpenSettings, onDismiss }: { onOpenSettings: () => void; onDismiss: () => void }) {
  return (
    <div role="status" className="mx-4 mt-3 flex items-center gap-2.5 rounded-lg border bg-card px-3 py-2 text-sm">
      <Info className="h-4 w-4 shrink-0 text-primary" aria-hidden />
      <span className="min-w-0 flex-1">
        Muxo can look up the original language of films and series on TMDB. It needs your own free API key.
      </span>
      <Button size="sm" variant="outline" className="shrink-0" onClick={onOpenSettings}>
        Add a key
      </Button>
      <Button size="icon" variant="ghost" className="-my-1 size-7 shrink-0" onClick={onDismiss} aria-label="Dismiss">
        <X aria-hidden />
      </Button>
    </div>
  );
}
