import { Check, CircleAlert, LoaderCircle, TriangleAlert } from "lucide-react";
import type { RowStatus } from "@/lib/subtitle-batch";
import { cn } from "@/lib/utils";

/** The status of a subtitle's newest job (D74): in the list's column and in the editor's head (D108). */
export function StatusCell({ status }: { status: RowStatus }) {
  const icon =
    status.tone === "running" ? (
      <LoaderCircle className="h-3.5 w-3.5 shrink-0 animate-spin text-primary" aria-hidden />
    ) : status.tone === "ok" ? (
      <Check className="h-3.5 w-3.5 shrink-0 text-success" aria-hidden />
    ) : status.tone === "warn" ? (
      <TriangleAlert className="h-3.5 w-3.5 shrink-0 text-warning" aria-hidden />
    ) : status.tone === "error" ? (
      <CircleAlert className="h-3.5 w-3.5 shrink-0 text-destructive" aria-hidden />
    ) : null;
  return (
    <div className="flex min-w-0 items-center gap-1.5">
      {icon}
      <span
        className={cn(
          "min-w-0 flex-1 truncate",
          // Only an error can be selected, to copy it; dragging over a row selects nothing else.
          status.tone === "error" && "text-destructive select-text",
          status.tone === "warn" && "text-warning",
          status.tone === "muted" && "text-muted-foreground",
        )}
        title={status.text}
      >
        {status.text}
      </span>
      {status.progress !== null && (
        <span className="flex shrink-0 items-center gap-1.5 tabular-nums text-muted-foreground">
          <span className="h-1.5 w-12 overflow-hidden rounded-pill bg-muted" aria-hidden>
            <span className="block h-full bg-primary" style={{ width: `${Math.round(status.progress * 100)}%` }} />
          </span>
          {Math.round(status.progress * 100)} %
        </span>
      )}
    </div>
  );
}
