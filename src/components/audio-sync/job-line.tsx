import { type ReactNode } from "react";
import { CircleAlert, CircleCheck, LoaderCircle, TriangleAlert, X } from "lucide-react";
import { Button } from "@/components/ui/button";
import { type JobPhase } from "@/lib/audio-sync";
import { cn } from "@/lib/utils";

/** The line beside a button while its job runs or once it ended; `done` follows a success. */
export function JobLine({ phase, onCancel, done }: { phase: JobPhase; onCancel: () => void; done?: ReactNode }) {
  if (phase.phase === "running") {
    return (
      <span className="flex min-w-0 items-center gap-2">
        <span role="status" className="flex min-w-0 items-center gap-2 text-xs text-muted-foreground">
          <LoaderCircle className="h-3.5 w-3.5 shrink-0 animate-spin text-primary" aria-hidden />
          <span className="truncate">{phase.text}</span>
          {/* The long message is cut short; the percent stays whole beside it. */}
          {phase.percent !== null && (
            <span className="shrink-0 whitespace-nowrap tabular-nums">{phase.percent} %</span>
          )}
        </span>
        <Button size="sm" variant="ghost" className="h-7 px-2 text-xs" onClick={onCancel}>
          <X aria-hidden />
          Cancel
        </Button>
      </span>
    );
  }
  const ok = phase.phase === "succeeded";
  const Icon = ok ? CircleCheck : CircleAlert;
  return (
    <span className="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1">
      <span
        role={ok ? "status" : "alert"}
        className={cn("flex min-w-0 items-start gap-1.5 text-xs", ok ? "text-success" : "text-destructive")}
      >
        <Icon className="mt-px h-3.5 w-3.5 shrink-0" aria-hidden />
        <span className="select-text">{phase.text}</span>
      </span>
      {ok && done}
    </span>
  );
}

/** A message under a row: why a button is off, or what went wrong starting it. */
export function Note({ text, tone }: { text: string; tone: "muted" | "warning" | "error" }) {
  const Icon = tone === "error" ? CircleAlert : TriangleAlert;
  return (
    <p
      role={tone === "error" ? "alert" : undefined}
      className={cn(
        "flex items-start gap-1.5 text-xs",
        tone === "muted" && "text-muted-foreground",
        tone === "warning" && "text-warning",
        tone === "error" && "text-destructive",
      )}
    >
      {tone !== "muted" && <Icon className="mt-px h-3.5 w-3.5 shrink-0" aria-hidden />}
      <span className="select-text">{text}</span>
    </p>
  );
}
