import { CircleAlert, LoaderCircle, RotateCcw, X } from "lucide-react";
import type { Job_Serialize } from "@/bindings";
import { CopyButton } from "@/components/copy-button";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

/** Job kind of the analysis (core: analysis::JOB_KIND). */
export const ANALYSIS_KIND = "analyze-files";

/** The newest analysis job, if any (the backend sends jobs newest first). */
export function latestAnalysis(jobs: Job_Serialize[]): Job_Serialize | undefined {
  return jobs.find((job) => job.kind === ANALYSIS_KIND);
}

export function isActive(job: Job_Serialize | undefined): boolean {
  return job !== undefined && (job.state === "queued" || job.state === "running");
}

type AnalysisStatusProps = {
  job: Job_Serialize | undefined;
  /** Files still waiting for an analysis. */
  pending: number;
  onCancel: (id: number) => void;
  onRetry: (id: number) => void;
};

/**
 * Progress of the running analysis with Cancel; after a cancelled, failed or interrupted analysis
 * that left files unanalysed, Retry. Nothing otherwise.
 */
export function AnalysisStatus({ job, pending, onCancel, onRetry }: AnalysisStatusProps) {
  if (job === undefined) return null;

  if (isActive(job)) {
    const percent = job.progress === null ? null : Math.round(job.progress * 100);
    return (
      <div className="mx-4 mt-3 flex flex-col gap-1.5 rounded-lg border px-3 py-2" aria-live="polite">
        <div className="flex items-center gap-2 text-sm">
          <LoaderCircle className="h-4 w-4 shrink-0 animate-spin text-primary" aria-hidden />
          <span className="font-medium">{job.title}</span>
          <span className="text-muted-foreground tabular-nums">
            {job.state === "queued" ? "Waiting…" : (job.message ?? "Starting…")}
          </span>
          <Button size="sm" variant="outline" className="ml-auto shrink-0" onClick={() => onCancel(job.id)}>
            <X aria-hidden />
            Cancel
          </Button>
        </div>
        <div
          role="progressbar"
          aria-label="Analysis progress"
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
      </div>
    );
  }

  const stopped = job.state === "cancelled" || job.state === "failed" || job.state === "interrupted";
  if (!stopped || pending === 0) return null;

  return (
    <div
      role="status"
      className="mx-4 mt-3 flex items-start gap-2.5 rounded-lg border border-warning bg-warning/10 px-3 py-2 text-sm"
    >
      <CircleAlert className="mt-0.5 h-4 w-4 shrink-0 text-warning" aria-hidden />
      <span className="flex min-w-0 flex-col gap-0.5">
        <span className="font-semibold tabular-nums">
          Analysis stopped: {pending} {pending === 1 ? "file is" : "files are"} not analysed
        </span>
        {job.state === "failed" && job.error && (
          <span className="select-text text-muted-foreground">{job.error}</span>
        )}
      </span>
      <Button size="sm" variant="outline" className="ml-auto shrink-0" onClick={() => onRetry(job.id)}>
        <RotateCcw aria-hidden />
        Retry
      </Button>
      {job.state === "failed" && job.error && <CopyButton text={job.error} />}
    </div>
  );
}
