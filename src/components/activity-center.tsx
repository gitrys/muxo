import { type ReactNode, useEffect, useId, useRef } from "react";
import { ChevronDown, ChevronUp, CircleAlert, CircleCheck, CircleX, LoaderCircle, X } from "lucide-react";
import { CopyButton } from "@/components/copy-button";
import { Button } from "@/components/ui/button";
import type {
  CenterAction,
  CenterCounts,
  CenterEntry,
  CenterTone,
  StripItem,
  StripTone,
} from "@/lib/activity-center";
import { cn } from "@/lib/utils";

const DOT: Record<CenterTone, string> = {
  running: "bg-primary",
  queued: "bg-muted-foreground",
  failed: "bg-destructive",
  warning: "bg-warning",
  info: "bg-primary",
  done: "bg-success",
};

const PILL: Record<CenterTone, string> = {
  running: "bg-primary/15 text-primary",
  queued: "bg-muted text-muted-foreground",
  failed: "bg-destructive/15 text-destructive",
  warning: "bg-warning/15 text-warning",
  info: "bg-primary/15 text-primary",
  done: "bg-success/15 text-success",
};

const STRIP_DOT: Record<StripTone, string> = {
  ok: "bg-success",
  warning: "bg-warning",
  off: "bg-muted-foreground",
  info: "bg-primary",
  pending: "bg-muted-foreground",
};

const STRIP_TEXT: Record<StripTone, string> = {
  ok: "text-success",
  warning: "text-warning",
  off: "text-muted-foreground",
  info: "text-primary",
  pending: "text-muted-foreground",
};

/** The words of each action; "copy" has its own button. */
const ACTION_LABEL: Record<Exclude<CenterAction["kind"], "copy">, string> = {
  cancel: "Cancel",
  retry: "Retry",
  confirmMatch: "Match is right",
  showFile: "Show in Main",
  showTools: "Show tools",
  showSubtitles: "Show",
  openOutput: "Open folder",
  revealSaved: "Show in folder",
  playSync: "Play",
  releasePage: "Release page",
};

/** The counters in words, for the toggle's name and tooltip. */
export function countsText(counts: CenterCounts): string {
  return [
    `${counts.active} running or waiting`,
    `${counts.needsYou} ${counts.needsYou === 1 ? "needs" : "need"} you`,
    `${counts.failed} failed`,
    `${counts.doneToday} done today`,
  ].join(", ");
}

function timeOf(ms: number | null): string {
  return ms === null ? "" : new Date(ms).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
}

function ActionButton({
  entry,
  action,
  primary,
  onAction,
}: {
  entry: CenterEntry;
  action: CenterAction;
  primary: boolean;
  onAction: (entry: CenterEntry, action: CenterAction) => void;
}) {
  if (action.kind === "copy") {
    return <CopyButton text={action.text} label={`Copy the error of ${entry.title}`} className="my-0 h-7 px-2 text-xs" />;
  }
  return (
    <Button
      size="sm"
      variant={primary ? "default" : "outline"}
      className="h-7 px-2 text-xs"
      aria-label={`${ACTION_LABEL[action.kind]}: ${entry.title}`}
      onClick={() => onAction(entry, action)}
    >
      {ACTION_LABEL[action.kind]}
    </Button>
  );
}

/** A row of the columns Running and Finished today: dot, title, detail, its buttons. */
function EntryRow({
  entry,
  onAction,
}: {
  entry: CenterEntry;
  onAction: (entry: CenterEntry, action: CenterAction) => void;
}) {
  const percent = entry.progress === null ? null : Math.round(entry.progress * 100);
  return (
    <li className="flex flex-col gap-1 border-b py-2 last:border-b-0">
      <div className="flex min-w-0 items-center gap-2">
        <span aria-hidden className={cn("size-2 shrink-0 rounded-full", DOT[entry.tone])} />
        <span className="min-w-0 flex-1 truncate text-sm" title={entry.title}>
          {entry.title}
        </span>
        {percent !== null && <span className="shrink-0 text-xs text-primary tabular-nums">{percent} %</span>}
        {entry.actions.map((action, i) => (
          <ActionButton key={i} entry={entry} action={action} primary={false} onAction={onAction} />
        ))}
      </div>
      {entry.progress !== null && (
        <div
          role="progressbar"
          aria-label={`${entry.title} progress`}
          aria-valuemin={0}
          aria-valuemax={100}
          aria-valuenow={percent ?? undefined}
          className="ml-4 h-1.5 overflow-hidden rounded-pill bg-muted"
        >
          <div className="h-full bg-primary transition-[width]" style={{ width: `${percent ?? 0}%` }} />
        </div>
      )}
      {(entry.detail !== null || entry.atMs !== null) && (
        <span className="ml-4 truncate text-xs text-muted-foreground" title={entry.detail ?? undefined}>
          {[entry.detail, timeOf(entry.atMs)].filter((part) => part !== null && part !== "").join(" · ")}
        </span>
      )}
    </li>
  );
}

/** A card of the column Needs you: pill, title, time, detail, its buttons and Dismiss. */
function EntryCard({
  entry,
  onAction,
  onDismiss,
}: {
  entry: CenterEntry;
  onAction: (entry: CenterEntry, action: CenterAction) => void;
  onDismiss: (key: string) => void;
}) {
  return (
    <li>
      <article aria-label={entry.title} className="flex flex-col gap-1.5 rounded-lg border bg-background px-3 py-2">
        <div className="flex min-w-0 items-center gap-2">
          {entry.tag !== null && (
            <span className={cn("shrink-0 rounded-pill px-2 py-0.5 text-2xs font-medium", PILL[entry.tone])}>{entry.tag}</span>
          )}
          <span className="min-w-0 flex-1 truncate text-sm font-semibold" title={entry.title}>
            {entry.title}
          </span>
          {entry.atMs !== null && <span className="shrink-0 text-xs text-muted-foreground tabular-nums">{timeOf(entry.atMs)}</span>}
        </div>
        {entry.detail !== null && (
          <p className="line-clamp-2 text-xs break-words text-muted-foreground select-text" title={entry.detail}>
            {entry.detail}
          </p>
        )}
        <div className="flex flex-wrap items-center gap-1.5">
          {entry.actions.map((action, i) => (
            <ActionButton key={i} entry={entry} action={action} primary={i === 0} onAction={onAction} />
          ))}
          <Button
            size="sm"
            variant="ghost"
            className="ml-auto h-7 px-2 text-xs text-muted-foreground"
            title="Hide until Muxo restarts; it comes back if it happens again"
            aria-label={`Dismiss: ${entry.title}`}
            onClick={() => onDismiss(entry.key)}
          >
            Dismiss
          </Button>
        </div>
      </article>
    </li>
  );
}

function Column({
  title,
  count,
  empty,
  highlight = false,
  className,
  children,
}: {
  title: string;
  count: number;
  empty: string;
  highlight?: boolean;
  className?: string;
  children: ReactNode;
}) {
  const id = useId();
  return (
    <section aria-labelledby={id} className={cn("flex min-h-0 min-w-0 flex-col px-4 py-3", className)}>
      <h2
        id={id}
        className={cn(
          "mb-1 shrink-0 text-2xs font-semibold tracking-wider uppercase",
          highlight ? "text-warning" : "text-muted-foreground",
        )}
      >
        {title} · <span className="tabular-nums">{count}</span>
      </h2>
      {count === 0 ? <p className="py-2 text-xs text-muted-foreground">{empty}</p> : <div className="min-h-0 flex-1 overflow-y-auto">{children}</div>}
    </section>
  );
}

/**
 * The activity center (D193) in the bottom bar: closed, one button with the counters; open, a
 * panel above the bar with the system strip and three columns, Running, Needs you and Finished
 * today. It never opens by itself; Esc, the button and × close it. "Needs you" turns the button
 * orange (warning) while something waits for the user.
 */
export function ActivityCenter({
  counts,
  running,
  needs,
  finished,
  strip,
  open,
  onOpenChange,
  onAction,
  onDismiss,
}: {
  counts: CenterCounts;
  running: CenterEntry[];
  needs: CenterEntry[];
  finished: CenterEntry[];
  strip: StripItem[];
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onAction: (entry: CenterEntry, action: CenterAction) => void;
  onDismiss: (key: string) => void;
}) {
  const panelId = useId();
  const toggle = useRef<HTMLButtonElement>(null);
  const close = () => {
    onOpenChange(false);
    toggle.current?.focus();
  };
  const closeRef = useRef(close);
  useEffect(() => {
    closeRef.current = close;
  });

  // Esc closes it wherever the focus is, unless a dialog or menu above it takes the key.
  useEffect(() => {
    if (!open) return;
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== "Escape" || event.defaultPrevented) return;
      if (document.querySelector('[role="dialog"], [role="alertdialog"], [role="menu"]') !== null) return;
      closeRef.current();
    };
    document.addEventListener("keydown", onKey);
    return () => document.removeEventListener("keydown", onKey);
  }, [open]);

  const attention = counts.needsYou > 0;
  const summary = countsText(counts);
  return (
    <>
      <Button
        ref={toggle}
        size="sm"
        variant="ghost"
        aria-expanded={open}
        aria-controls={panelId}
        aria-label={`Activity: ${summary}`}
        title={`Activity: ${summary}`}
        onClick={() => onOpenChange(!open)}
        className={cn(
          "h-7 shrink-0 gap-2 border px-2 text-xs tabular-nums",
          attention ? "border-warning bg-warning/15 text-foreground hover:bg-warning/25" : "border-transparent",
        )}
      >
        <span className="flex items-center gap-1" aria-hidden>
          <LoaderCircle className={cn("size-3.5", counts.active > 0 ? "text-primary" : "text-muted-foreground")} />
          {counts.active}
        </span>
        <span className="flex items-center gap-1" aria-hidden>
          <CircleAlert className={cn("size-3.5", attention ? "text-warning" : "text-muted-foreground")} />
          {counts.needsYou}
        </span>
        <span className="flex items-center gap-1" aria-hidden>
          <CircleX className={cn("size-3.5", counts.failed > 0 ? "text-destructive" : "text-muted-foreground")} />
          {counts.failed}
        </span>
        <span className="flex items-center gap-1" aria-hidden>
          <CircleCheck className={cn("size-3.5", counts.doneToday > 0 ? "text-success" : "text-muted-foreground")} />
          {counts.doneToday}
        </span>
        {open ? <ChevronDown className="size-3" aria-hidden /> : <ChevronUp className="size-3" aria-hidden />}
      </Button>
      {open && (
        <section
          id={panelId}
          aria-label="Activity"
          className="absolute right-0 bottom-full left-0 z-30 flex h-96 flex-col border-t border-t-primary bg-card text-foreground shadow-lg"
        >
          <div className="flex min-h-9 shrink-0 items-center gap-4 overflow-x-auto border-b px-4 text-xs">
            <span className="shrink-0 text-2xs font-semibold tracking-wider text-muted-foreground uppercase">System</span>
            <ul className="flex min-w-0 flex-1 items-center gap-4" aria-label="System">
              {strip.map((item) => (
                <li key={item.key} className="flex shrink-0 items-center gap-1.5 whitespace-nowrap">
                  <span aria-hidden className={cn("size-2 rounded-full", STRIP_DOT[item.tone])} />
                  {item.label} <span className={STRIP_TEXT[item.tone]}>{item.value}</span>
                </li>
              ))}
            </ul>
            <Button
              size="sm"
              variant="ghost"
              className="size-6 shrink-0 p-0 has-[>svg]:px-0"
              aria-label="Close the activity"
              title="Close (Esc)"
              onClick={close}
            >
              <X aria-hidden />
            </Button>
          </div>
          <div className="grid min-h-0 flex-1 grid-cols-[minmax(0,1fr)_minmax(0,1.5fr)_minmax(0,1fr)]">
            <Column title="Running" count={running.length} empty="Nothing runs." className="border-r">
              <ul>
                {running.map((entry) => (
                  <EntryRow key={entry.key} entry={entry} onAction={onAction} />
                ))}
              </ul>
            </Column>
            <Column
              title="Needs you"
              count={needs.length}
              empty="Nothing needs you."
              highlight={needs.length > 0}
              className="border-r bg-muted/30"
            >
              <ul className="flex flex-col gap-2 pb-1">
                {needs.map((entry) => (
                  <EntryCard key={entry.key} entry={entry} onAction={onAction} onDismiss={onDismiss} />
                ))}
              </ul>
            </Column>
            <Column title="Finished today" count={finished.length} empty="Nothing finished today.">
              <ul>
                {finished.map((entry) => (
                  <EntryRow key={entry.key} entry={entry} onAction={onAction} />
                ))}
              </ul>
            </Column>
          </div>
        </section>
      )}
    </>
  );
}
