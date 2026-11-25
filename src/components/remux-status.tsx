import { useState } from "react";
import {
  CircleAlert,
  CircleCheck,
  Clock,
  FolderOpen,
  LoaderCircle,
  PencilLine,
  RotateCcw,
  Shuffle,
  TriangleAlert,
  X,
} from "lucide-react";
import type { FileWork_Serialize, QuickEdit_Serialize } from "@/bindings";
import { CopyButton } from "@/components/copy-button";
import { Button } from "@/components/ui/button";
import type { Activity } from "@/lib/activity";
import { QUICK_EDIT_BLOCKER_TEXT } from "@/lib/remux-jobs";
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

/**
 * One piece of work running now, in the bottom bar (D38): "Analysis · Analysed 120 of 451 files",
 * a short bar and Cancel. Inside the bar, so nothing above moves while it comes and goes.
 */
function ActivityPart({ activity, onCancel }: { activity: Activity; onCancel: (id: number) => void }) {
  return (
    <span className="flex min-w-0 items-center gap-1.5">
      <LoaderCircle className="h-3.5 w-3.5 shrink-0 animate-spin text-primary" aria-hidden />
      <span className="shrink-0 font-medium text-foreground tabular-nums">{activity.label}</span>
      {activity.detail && (
        <span className="min-w-0 truncate tabular-nums" title={activity.detail}>
          {activity.detail}
        </span>
      )}
      <span className="w-16 shrink-0">
        <ProgressBar value={activity.progress} label={`${activity.label} progress`} />
      </span>
      <Button
        size="sm"
        variant="ghost"
        className="h-7 shrink-0 px-2 text-xs"
        onClick={() => activity.cancel.forEach((id) => onCancel(id))}
        aria-label={`Cancel ${activity.label}`}
      >
        <X aria-hidden />
        {activity.cancel.length > 1 ? "Cancel all" : "Cancel"}
      </Button>
    </span>
  );
}

/**
 * The bar at the bottom of Main: on the left what runs now (remux, analysis, TMDB lookup, D38),
 * then the output folder with "Change…" and the remux button. Its height never changes.
 */
export function RemuxBar({
  outputDir,
  count,
  selected,
  oneOpen,
  activities,
  onCancel,
  onChooseOutputDir,
  onOpenOutputDir,
  onRemux,
}: {
  outputDir: string | null;
  /** Files the button remuxes: the selected ones, or all ready ones. The files to review first
   * show in the quick filter "Review" of the file list (D41), not here. */
  count: number;
  selected: boolean;
  /** One file is open in the details, which has its own Remux: the button says "all" (ta_01). */
  oneOpen: boolean;
  /** What runs now; nothing shown when empty. */
  activities: Activity[];
  onCancel: (id: number) => void;
  onChooseOutputDir: () => void;
  onOpenOutputDir: () => void;
  onRemux: () => void;
}) {
  return (
    <footer className="flex items-center gap-3 border-t px-3 py-2 text-xs text-muted-foreground">
      <div className="flex min-w-0 flex-1 items-center gap-4" aria-live="polite">
        {activities.map((activity) => (
          <ActivityPart key={activity.key} activity={activity} onCancel={onCancel} />
        ))}
      </div>
      <span className="flex min-w-0 shrink items-center gap-1.5">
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
      <Button size="sm" className="shrink-0" disabled={count === 0} onClick={onRemux}>
        <Shuffle aria-hidden />
        {count === 0
          ? "Nothing to remux"
          : selected
            ? `Remux ${count} selected`
            : `Remux ${oneOpen ? "all " : ""}${count} ready`}
      </Button>
    </footer>
  );
}

/** One line in the file list: where the file stands with its remux or Quick-Edit (D83). */
export function RemuxStateLine({ work }: { work: FileWork_Serialize }) {
  switch (work.state) {
    case "waiting":
      return (
        <span className="flex items-center gap-1.5 text-xs text-muted-foreground">
          <Clock className="h-3.5 w-3.5 shrink-0" aria-hidden />
          {work.kind === "quickEdit" ? "Waiting to edit in place" : "Waiting to remux"}
        </span>
      );
    case "running": {
      if (work.kind === "quickEdit") {
        return (
          <span className="flex items-center gap-1.5 text-xs text-muted-foreground">
            <LoaderCircle className="h-3.5 w-3.5 shrink-0 animate-spin text-primary" aria-hidden />
            Editing in place…
          </span>
        );
      }
      const percent = work.progress === null ? null : Math.round(work.progress * 100);
      return (
        <span className="flex items-center gap-1.5 text-xs text-muted-foreground tabular-nums">
          <LoaderCircle className="h-3.5 w-3.5 shrink-0 animate-spin text-primary" aria-hidden />
          Remuxing{percent === null ? "…" : ` ${percent} %`}
        </span>
      );
    }
    case "failed":
      return (
        <span className="flex items-center gap-1.5 text-xs text-destructive" title={work.error ?? undefined}>
          <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
          {work.kind === "quickEdit" ? "Edit in place failed" : "Remux failed"}
        </span>
      );
    case "done":
      return (
        <span className="flex items-center gap-1.5 text-xs text-success" title={work.record?.output}>
          <CircleCheck className="h-3.5 w-3.5 shrink-0" aria-hidden />
          {work.inPlace ? "Done · edited in place" : "Done"}
          {work.record !== null && work.record.warnings !== null && (
            <span className="text-warning">· with warnings</span>
          )}
        </span>
      );
  }
}

function formatTime(ms: number | null): string {
  return ms === null ? "" : new Date(ms).toLocaleString();
}

function noticeTitle(quick: boolean, running: boolean): string {
  if (quick) return running ? "Editing in place" : "Waiting to edit in place";
  return running ? "Remuxing" : "Waiting to remux";
}

/**
 * The remux or Quick-Edit of the file shown in the details: progress with Cancel, the result,
 * or the error with Retry. A running Quick-Edit has no Cancel: stopping mkvpropedit while it
 * writes could damage the file (D28).
 */
export function FileRemuxNotice({
  work,
  onCancel,
  onRetry,
  onReveal,
}: {
  work: FileWork_Serialize | undefined;
  onCancel: (id: number) => void;
  onRetry: (id: number) => void;
  onReveal: () => void;
}) {
  if (work === undefined) return null;
  switch (work.state) {
    case "waiting":
    case "running": {
      const quick = work.kind === "quickEdit";
      const running = work.state === "running";
      const cancellable = !(quick && running);
      return (
        <div className="mx-4 mt-3 flex flex-col gap-1.5 rounded-lg border px-3 py-2" aria-live="polite">
          <div className="flex items-center gap-2 text-sm">
            {running ? (
              <LoaderCircle className="h-4 w-4 shrink-0 animate-spin text-primary" aria-hidden />
            ) : (
              <Clock className="h-4 w-4 shrink-0 text-muted-foreground" aria-hidden />
            )}
            <span className="font-medium">{noticeTitle(quick, running)}</span>
            <span className="text-muted-foreground">
              {cancellable
                ? "Changes to the tracks are locked until it ends."
                : "mkvpropedit is writing into the original file; this cannot be cancelled."}
            </span>
            {cancellable && (
              <Button size="sm" variant="outline" className="ml-auto shrink-0" onClick={() => onCancel(work.job)}>
                <X aria-hidden />
                Cancel
              </Button>
            )}
          </div>
          {work.state === "running" && !quick && (
            <ProgressBar value={work.progress} label="Remux progress of this file" />
          )}
        </div>
      );
    }
    case "failed": {
      const what = work.kind === "quickEdit" ? "Editing in place" : "The remux";
      return (
        <div
          role="alert"
          className="mx-4 mt-3 flex items-start gap-2.5 rounded-lg border border-destructive bg-destructive/10 px-3 py-2 text-sm"
        >
          <CircleAlert className="mt-0.5 h-4 w-4 shrink-0 text-destructive" aria-hidden />
          <span className="flex min-w-0 flex-col gap-0.5">
            <span className="font-semibold">
              {what} {work.interrupted ? "was interrupted" : "failed"}
            </span>
            {work.error && <span className="select-text break-words text-muted-foreground">{work.error}</span>}
          </span>
          <Button size="sm" variant="outline" className="ml-auto shrink-0" onClick={() => onRetry(work.job)}>
            <RotateCcw aria-hidden />
            Retry
          </Button>
          {work.error && <CopyButton text={work.error} />}
        </div>
      );
    }
    case "done": {
      // A listed file always has its record; without one there is nothing to show here.
      const record = work.record;
      if (record === null) return null;
      const inPlace = work.inPlace;
      return (
        <div role="status" className="mx-4 mt-3 flex items-start gap-2.5 rounded-lg border bg-card px-3 py-2 text-sm">
          {record.warnings === null ? (
            <CircleCheck className="mt-0.5 h-4 w-4 shrink-0 text-success" aria-hidden />
          ) : (
            <TriangleAlert className="mt-0.5 h-4 w-4 shrink-0 text-warning" aria-hidden />
          )}
          <span className="flex min-w-0 flex-col gap-0.5">
            {inPlace ? (
              <span>
                <span className="font-semibold">Done:</span> edited in place
                <span className="text-muted-foreground"> · {formatTime(record.atMs)}</span>
              </span>
            ) : (
              <span>
                <span className="font-semibold">Done:</span> remuxed to{" "}
                <span className="select-text break-all">{record.output}</span>
                <span className="text-muted-foreground"> · {formatTime(record.atMs)}</span>
              </span>
            )}
            {record.warnings !== null && (
              <span className="select-text break-words text-muted-foreground">
                {inPlace ? "mkvpropedit" : "mkvmerge"} warnings: {record.warnings}
              </span>
            )}
            <span className="text-xs text-muted-foreground">
              A change to the tracks takes the file out of “Done”, so it can be written again.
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
}

/**
 * "Edit in place" (Quick-Edit, D28): asks first in the same row, since it writes into the
 * original file. When the proposal cannot be written in place, the button looks off and its
 * tooltip says why (D28 addendum 2026-11-25): `aria-disabled`, not `disabled`, since a disabled button takes no
 * pointer (`disabled:pointer-events-none`) and so would never show its tooltip. While a remux
 * runs it is disabled for real; the remux notice says why.
 */
export function QuickEditButton({
  quickEdit,
  count = 1,
  disabled,
  onConfirm,
}: {
  /** The proposal's check; `null` for several files (then `count` says how many can). */
  quickEdit: QuickEdit_Serialize | null;
  count?: number;
  disabled: boolean;
  onConfirm: () => void;
}) {
  const [asking, setAsking] = useState(false);
  const blocker = quickEdit?.blocker ?? null;
  const why = blocker === null ? null : QUICK_EDIT_BLOCKER_TEXT[blocker];
  const label = quickEdit === null ? `Edit ${count} in place` : "Edit in place";
  if (!asking) {
    // Blocked by the proposal: looks off, keeps the pointer for the tooltip and the focus.
    const blocked = why !== null && !disabled;
    return (
      <Button
        size="sm"
        variant="outline"
        className={cn(
          "shrink-0",
          blocked && "cursor-default opacity-50 hover:bg-background hover:text-foreground dark:hover:bg-input/30",
        )}
        disabled={disabled || count === 0}
        aria-disabled={blocked || undefined}
        title={why ?? "Write the names, languages and flags into the original file (mkvpropedit)"}
        aria-label={why === null ? label : `${label}: not possible. ${why}`}
        onClick={() => {
          if (!blocked) setAsking(true);
        }}
      >
        <PencilLine aria-hidden />
        {label}
      </Button>
    );
  }
  const changed = quickEdit?.changed ?? 0;
  const question =
    quickEdit === null
      ? `Write the changes into ${count} original ${count === 1 ? "file" : "files"}?`
      : `Write ${changed} changed ${changed === 1 ? "track" : "tracks"} into the original file?`;
  return (
    <span role="group" aria-label={question} className="flex shrink-0 items-center gap-2">
      <span className="text-xs text-muted-foreground">{question}</span>
      <Button
        size="sm"
        autoFocus
        onClick={() => {
          setAsking(false);
          onConfirm();
        }}
      >
        Edit in place
      </Button>
      <Button size="sm" variant="ghost" onClick={() => setAsking(false)}>
        Cancel
      </Button>
    </span>
  );
}
