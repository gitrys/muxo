import { type ReactNode, useState } from "react";
import {
  ChevronUp,
  CircleAlert,
  CircleCheck,
  Clock,
  FolderOpen,
  LoaderCircle,
  PencilLine,
  Power,
  RotateCcw,
  Settings,
  TriangleAlert,
  Shuffle,
  X,
} from "lucide-react";
import type { AfterJobs, FileWork_Serialize, PowerOffers, QuickEdit_Serialize, Server, WriteKind } from "@/bindings";
import { CopyButton } from "@/components/copy-button";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { Popover, PopoverContent, PopoverTrigger } from "@/components/ui/popover";
import type { Activity, FooterAction, FooterRow, FooterTone, FooterView } from "@/lib/activity";
import {
  AFTER_JOBS_CHOICES,
  SERVER_SLEEP_HINT,
  afterJobsSummary,
  offerNote,
  offerOf,
  serverName,
  serverNote,
} from "@/lib/power";
import { QUICK_EDIT_BLOCKER_TEXT, type RemuxChoice, type RemuxScope, remuxButtonText, remuxButtonTitle } from "@/lib/remux-jobs";
import { keepOnLabel } from "@/lib/servers";
import { blockedProps } from "@/lib/blocked";
import { cn } from "@/lib/utils";

const BAR_FILL: Record<FooterTone, string> = {
  running: "bg-primary",
  done: "bg-success",
  warning: "bg-warning",
  failed: "bg-destructive",
  idle: "bg-primary",
};

function ProgressBar({ value, label, tone = "running" }: { value: number | null; label: string; tone?: FooterTone }) {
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
        className={cn("h-full transition-[width]", BAR_FILL[tone], percent === null && "w-1/3 animate-pulse")}
        style={percent === null ? undefined : { width: `${percent}%` }}
      />
    </div>
  );
}

const ROW_TEXT: Record<FooterTone, string> = {
  running: "text-foreground",
  done: "text-foreground",
  warning: "text-warning",
  failed: "text-destructive",
  idle: "text-muted-foreground",
};

/** The small icon buttons at the end of a row: fixed size, so the bars never move (D125). */
const ICON_BUTTON = "h-[18px] w-5 shrink-0 rounded-sm p-0 has-[>svg]:px-0 [&_svg:not([class*='size-'])]:size-3";

function RowAction({
  action,
  onCancel,
  onRetry,
  onReveal,
}: {
  action: FooterAction;
  onCancel: (id: number) => void;
  onRetry: (id: number) => void;
  onReveal: (path: string) => void;
}) {
  switch (action.kind) {
    case "cancel":
      return (
        <Button
          size="sm"
          variant="ghost"
          className={ICON_BUTTON}
          title={action.label}
          aria-label={action.label}
          onClick={() => action.jobs.forEach((id) => onCancel(id))}
        >
          <X aria-hidden />
        </Button>
      );
    case "reveal":
      return (
        <Button
          size="sm"
          variant="ghost"
          className={ICON_BUTTON}
          title="Show in folder"
          aria-label="Show in folder"
          onClick={() => onReveal(action.path)}
        >
          <FolderOpen aria-hidden />
        </Button>
      );
    case "copy":
      return <CopyButton text={action.text} label="Copy the error" iconOnly className={cn(ICON_BUTTON, "my-0")} />;
    case "retry":
      return (
        <Button
          size="sm"
          variant="ghost"
          className={ICON_BUTTON}
          title="Retry this file"
          aria-label="Retry this file"
          onClick={() => onRetry(action.job)}
        >
          <RotateCcw aria-hidden />
        </Button>
      );
  }
}

/** Running work the two rows do not show, behind "+N": each with its bar and Cancel. */
function MoreWork({ more, onCancel }: { more: Activity[]; onCancel: (id: number) => void }) {
  return (
    <Popover>
      <PopoverTrigger asChild>
        <Button
          size="sm"
          variant="ghost"
          className={cn(ICON_BUTTON, "text-2xs tabular-nums")}
          title={`${more.length} more running`}
          aria-label={`${more.length} more running`}
        >
          +{more.length}
        </Button>
      </PopoverTrigger>
      <PopoverContent side="top" align="start" className="flex w-80 flex-col gap-3 text-xs">
        {more.map((activity) => (
          <div key={activity.key} className="flex flex-col gap-1">
            <div className="flex min-w-0 items-center gap-2">
              <span className="shrink-0 font-medium">{activity.label}</span>
              {activity.detail && (
                <span className="min-w-0 truncate text-muted-foreground" title={activity.detail}>
                  {activity.detail}
                </span>
              )}
              <Button
                size="sm"
                variant="ghost"
                className="ml-auto h-7 shrink-0 px-2 text-xs"
                onClick={() => activity.cancel.forEach((id) => onCancel(id))}
                aria-label={`Cancel ${activity.label}`}
              >
                <X aria-hidden />
                {activity.cancel.length > 1 ? "Cancel all" : "Cancel"}
              </Button>
            </div>
            <ProgressBar value={activity.progress} label={`${activity.label} progress`} />
          </div>
        ))}
      </PopoverContent>
    </Popover>
  );
}

/** One of the rows "Job" and "Batch": label, bar, percent, text, icon buttons (D125). */
function FooterRowView({
  name,
  row,
  muted,
  extra,
  onCancel,
  onRetry,
  onReveal,
}: {
  name: "Job" | "Batch";
  row: FooterRow;
  /** The Batch row's text is quieter than the Job row's, unless it reports a failure. */
  muted: boolean;
  extra?: ReactNode;
  onCancel: (id: number) => void;
  onRetry: (id: number) => void;
  onReveal: (path: string) => void;
}) {
  const percent = row.value === null || row.tone === "idle" ? "" : `${Math.round(row.value * 100)} %`;
  return (
    <>
      <span className="text-2xs font-semibold tracking-wide uppercase" aria-hidden>
        {name}
      </span>
      <ProgressBar
        value={row.value}
        tone={row.tone}
        label={name === "Job" ? "Progress of this file" : "Progress of all files"}
      />
      <span className="text-right text-foreground tabular-nums">{percent}</span>
      <span
        className={cn("min-w-0 truncate", muted && row.tone !== "failed" && row.tone !== "warning" ? "text-muted-foreground" : ROW_TEXT[row.tone])}
        title={row.text || undefined}
      >
        {row.text}
      </span>
      <span className="flex h-[18px] items-center justify-end gap-0.5">
        {row.actions.map((action, i) => (
          <RowAction key={i} action={action} onCancel={onCancel} onRetry={onRetry} onReveal={onReveal} />
        ))}
        {extra}
      </span>
    </>
  );
}

/** The part of the bottom bar only Main has: the output folder and the remux button. */
export type RemuxPart = {
  outputDir: string | null;
  /** The files the button remuxes and what it leaves out ([`remuxChoice`], D221): of the selected
   * ones, the shown series or season (D126), or all. */
  choice: RemuxChoice;
  /** What it takes, for its words ([`remuxButtonText`]). */
  scope: RemuxScope;
  onChooseOutputDir: () => void;
  onOpenOutputDir: () => void;
  onRemux: () => void;
};

/**
 * The bar at the bottom of the working tabs: on the left two rows, "Job" for what runs now and
 * "Batch" for all of it (D125, replacing the activities of D38 and the notice in the details);
 * then, on Main only, the output folder with "Change…" and the remux button; the menu of what
 * the PC does after the jobs everywhere (D125 addendum); the counters of the activity center
 * beside the rows (D193). Its height never changes: 49 px as
 * before, two rows of 18 px between 6 px of padding.
 */
export function RemuxBar({
  remux,
  footer,
  afterJobs,
  powerOffers,
  onAfterJobs,
  afterJobsServer,
  servers,
  onAfterJobsServer,
  onPowerMenu,
  onPowerSettings,
  onCancel,
  onRetry,
  onReveal,
  activity,
}: {
  /** The output folder and the remux button; null on the tabs besides Main. */
  remux: RemuxPart | null;
  /** What the two rows show ([`footerView`]). */
  footer: FooterView;
  /** What the PC does when all jobs are done (D134), switched in the menu beside the button. */
  afterJobs: AfterJobs;
  /** What the system offers of the actions; null until it answered. */
  powerOffers: PowerOffers | null;
  onAfterJobs: (action: AfterJobs) => void;
  /** The server put to sleep when all jobs are done (D162); null keeps it on. */
  afterJobsServer: number | null;
  /** The saved servers; null until read. */
  servers: readonly Server[] | null;
  onAfterJobsServer: (id: number | null) => void;
  /** The menu opens: ask the system again (hibernation can change while Muxo runs). */
  onPowerMenu: () => void;
  /** Opens Settings › Power. */
  onPowerSettings: () => void;
  onCancel: (id: number) => void;
  onRetry: (id: number) => void;
  onReveal: (path: string) => void;
  /** The activity center (D193): its counters sit beside the rows, its panel opens above the bar. */
  activity?: ReactNode;
}) {
  const handlers = { onCancel, onRetry, onReveal };
  return (
    <footer className="relative flex h-[49px] shrink-0 items-center gap-5 border-t px-3 py-1.5 text-xs text-muted-foreground">
      <div
        className="grid min-w-0 flex-1 grid-cols-[auto_minmax(7.5rem,1fr)_2.75rem_minmax(0,1fr)_2.75rem] grid-rows-[18px_18px] items-center gap-x-2.5"
        aria-live="polite"
      >
        <FooterRowView name="Job" row={footer.job} muted={false} {...handlers} />
        <FooterRowView
          name="Batch"
          row={footer.batch}
          muted
          extra={footer.more.length > 0 ? <MoreWork more={footer.more} onCancel={onCancel} /> : undefined}
          {...handlers}
        />
      </div>
      {activity}
      {remux !== null && (
        <>
          <span aria-hidden className="h-7 w-px shrink-0 bg-border" />
          <span className="flex min-w-0 shrink items-center gap-1.5">
            {/* Below 1280 px its room goes to the longer words of the remux button (D221). */}
            <span className="shrink-0 max-xl:sr-only">Output folder:</span>
            {remux.outputDir === null ? (
              <span className="italic">not chosen</span>
            ) : (
              <span className="min-w-0 truncate select-text text-foreground" title={remux.outputDir}>
                {remux.outputDir}
              </span>
            )}
            <Button
              size="sm"
              variant="ghost"
              className="h-7 shrink-0 px-2 text-xs"
              disabled={remux.outputDir === null}
              onClick={remux.onOpenOutputDir}
              aria-label="Open the output folder"
            >
              <FolderOpen aria-hidden />
              Open
            </Button>
            <Button size="sm" variant="ghost" className="h-7 shrink-0 px-2 text-xs" onClick={remux.onChooseOutputDir}>
              Change…
            </Button>
          </span>
        </>
      )}
      <AfterJobsMenu
        value={afterJobs}
        offers={powerOffers}
        onOpen={onPowerMenu}
        onChange={onAfterJobs}
        server={afterJobsServer}
        servers={servers}
        onServer={onAfterJobsServer}
        onSettings={onPowerSettings}
      />
      {remux !== null && (
        <RemuxButton remux={remux} />
      )}
    </footer>
  );
}

/** The remux button: without a file to take it looks off, and its tooltip says why (style guide §7). */
function RemuxButton({ remux }: { remux: RemuxPart }) {
  const { choice, scope, onRemux } = remux;
  const count = choice.paths.length;
  const text = remuxButtonText(count, scope, choice.review);
  const title = remuxButtonTitle(choice);
  const { className, ...blocked } = blockedProps(count === 0 ? (title ?? text) : null, text, title, "default");
  return (
    <Button size="sm" {...blocked} className={cn("shrink-0", className)} onClick={() => count > 0 && onRemux()}>
      <Shuffle aria-hidden />
      {text}
    </Button>
  );
}

/** The value of "Keep on" in the server group of the menu (D162). */
const KEEP_SERVER_ON = "keep";

/**
 * What the PC does when all jobs are done (D134 addendum), and which server goes to sleep before
 * (D162): always shown, quiet at "nothing" and marked otherwise, so a chosen shutdown is seen; the
 * menu switches it at once.
 */
function AfterJobsMenu({
  value,
  offers,
  onOpen,
  onChange,
  server,
  servers,
  onServer,
  onSettings,
}: {
  value: AfterJobs;
  offers: PowerOffers | null;
  onOpen: () => void;
  onChange: (action: AfterJobs) => void;
  server: number | null;
  servers: readonly Server[] | null;
  onServer: (id: number | null) => void;
  onSettings: () => void;
}) {
  const chosen = value !== "nothing" || server !== null;
  const label = afterJobsSummary(value, serverName(servers, server));
  // A saved choice the system no longer offers stays, with a warning instead of a silent change;
  // so does a server that is gone or not set up.
  const pcProblem = offerNote(offerOf(offers, value));
  const serverProblem = serverNote(servers, server);
  const problem = pcProblem ?? (serverProblem === null ? null : { blocked: true, text: serverProblem });
  // The chosen server stays listed even when it cannot sleep, so the warning has a place.
  const sleepable = (servers ?? []).filter((s) => s.sshReady || s.id === server);
  return (
    <DropdownMenu onOpenChange={(open) => open && onOpen()}>
      <DropdownMenuTrigger asChild>
        <Button
          size="sm"
          variant="ghost"
          className={cn(
            "h-7 shrink-0 gap-1 border px-2 text-xs whitespace-nowrap",
            chosen ? "border-primary/60 bg-primary/15 text-foreground hover:bg-primary/25" : "border-transparent",
          )}
          title={`When all jobs are done after a remux: ${label}${chosen ? ", after a 60 s countdown" : ""}${problem ? `\n${problem.text}` : ""}`}
          aria-label={`When all jobs are done: ${label}${problem ? ` (${problem.text})` : ""}`}
        >
          {problem ? (
            <TriangleAlert className="text-warning" aria-hidden />
          ) : (
            <Power className={chosen ? "text-primary" : undefined} aria-hidden />
          )}
          Then: {label}
          <ChevronUp className="size-3" aria-hidden />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent side="top" align="end" className="w-72">
        <DropdownMenuLabel className="text-xs font-normal text-muted-foreground">When all jobs are done</DropdownMenuLabel>
        <DropdownMenuRadioGroup value={value} onValueChange={(next) => onChange(next as AfterJobs)}>
          {AFTER_JOBS_CHOICES.map((choice) => {
            const note = offerNote(offerOf(offers, choice.value));
            return (
              <DropdownMenuRadioItem
                key={choice.value}
                value={choice.value}
                // Greyed out, unless it is the saved choice: that one stays, with its warning.
                disabled={note?.blocked === true && choice.value !== value}
                className="items-start text-xs"
              >
                <span className="flex min-w-0 flex-col">
                  <span className="flex items-center gap-1.5">
                    {choice.label}
                    {note && <TriangleAlert className="size-3 text-warning" aria-hidden />}
                  </span>
                  {note && <span className="text-2xs whitespace-normal text-muted-foreground">{note.text}</span>}
                </span>
              </DropdownMenuRadioItem>
            );
          })}
        </DropdownMenuRadioGroup>
        {((servers !== null && servers.length > 0) || server !== null) && (
          <>
            <DropdownMenuSeparator />
            <DropdownMenuLabel className="text-xs font-normal text-muted-foreground">Server, before that</DropdownMenuLabel>
            <DropdownMenuRadioGroup
              value={server === null ? KEEP_SERVER_ON : String(server)}
              onValueChange={(next) => onServer(next === KEEP_SERVER_ON ? null : Number(next))}
            >
              <DropdownMenuRadioItem value={KEEP_SERVER_ON} className="text-xs">
                Keep on
              </DropdownMenuRadioItem>
              {sleepable.map((s) => {
                const note = serverNote(servers, s.id);
                return (
                  <DropdownMenuRadioItem
                    key={s.id}
                    value={String(s.id)}
                    disabled={note !== null && s.id !== server}
                    className="items-start text-xs"
                  >
                    <span className="flex min-w-0 flex-col">
                      <span className="flex items-center gap-1.5">
                        Sleep {s.name}
                        {note && <TriangleAlert className="size-3 text-warning" aria-hidden />}
                      </span>
                      {note && <span className="text-2xs whitespace-normal text-muted-foreground">{note}</span>}
                      {note === null && s.keepOn.length > 0 && (
                        <span className="text-2xs whitespace-normal text-muted-foreground">
                          Keeps on {s.keepOn.map(keepOnLabel).join("; ")}
                        </span>
                      )}
                    </span>
                  </DropdownMenuRadioItem>
                );
              })}
            </DropdownMenuRadioGroup>
            <p className="px-2 pb-1.5 text-2xs text-muted-foreground">
              {sleepable.length === 0 ? "Set up suspend for a server in Settings › Servers first." : SERVER_SLEEP_HINT}
            </p>
          </>
        )}
        <DropdownMenuSeparator />
        <DropdownMenuItem className="text-xs" onSelect={onSettings}>
          <Settings aria-hidden />
          Power settings…
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

function formatTime(ms: number | null): string {
  return ms === null ? "" : new Date(ms).toLocaleString();
}

/** The words of each kind of write in a file's line (D83); an audio merge is Audio sync's (D141). */
const WAITING_TEXT: Record<WriteKind, string> = {
  remux: "Waiting to remux",
  quickEdit: "Waiting to edit in place",
  audioMerge: "Waiting to add an audio track",
};
const RUNNING_TEXT: Record<WriteKind, string> = {
  remux: "Remuxing",
  quickEdit: "Editing in place",
  audioMerge: "Adding an audio track",
};
/** A failed audio merge does not show here (the backend says so), only in Audio sync. */
const FAILED_TEXT: Record<WriteKind, string> = {
  remux: "Remux",
  quickEdit: "Edit in place",
  audioMerge: "Adding an audio track",
};
const CANCEL_TEXT: Record<WriteKind, string> = {
  remux: "Cancel the remux",
  quickEdit: "Cancel the edit in place",
  audioMerge: "Cancel adding the audio track",
};

/** What a locked file's line says on hover: why its tracks cannot be changed now. */
function lockedTitle(work: Extract<FileWork_Serialize, { state: "waiting" | "running" }>): string {
  if (work.kind === "quickEdit" && work.state === "running") {
    return "mkvpropedit is writing into the original file; this cannot be cancelled.";
  }
  return work.kind === "audioMerge"
    ? "Audio sync adds a track to this file. Changes to the tracks are locked until it ends."
    : "Changes to the tracks are locked until it ends.";
}

/**
 * A done file's line on hover: where it went, when, how it differs from the plan (D131), the
 * warnings, and how to write it again.
 */
function doneTitle(work: Extract<FileWork_Serialize, { state: "done" }>): string | undefined {
  const record = work.record;
  if (record === null) return undefined;
  const lines = [
    work.inPlace ? "Edited in place" : `Remuxed to ${record.output}`,
    formatTime(record.atMs),
    record.differences.length === 0 ? "" : `Differs from the plan:\n${record.differences.join("\n")}`,
    record.warnings === null ? "" : `${work.inPlace ? "mkvpropedit" : "mkvmerge"} warnings: ${record.warnings}`,
    "A change to the tracks takes the file out of “Done”, so it can be written again.",
  ];
  return lines.filter((line) => line !== "").join("\n");
}

/**
 * One line in the file list and beside the title of the details: where the file stands with its
 * remux or Quick-Edit (D83). The details add [`FileWorkActions`] behind it (D125).
 */
export function RemuxStateLine({ work }: { work: FileWork_Serialize }) {
  switch (work.state) {
    case "waiting":
      return (
        <span className="flex items-center gap-1.5 text-xs text-muted-foreground" title={lockedTitle(work)}>
          <Clock className="h-3.5 w-3.5 shrink-0" aria-hidden />
          {WAITING_TEXT[work.kind]}
        </span>
      );
    case "running": {
      // mkvpropedit reports no progress worth showing.
      const percent = work.kind === "quickEdit" || work.progress === null ? null : Math.round(work.progress * 100);
      return (
        <span className="flex items-center gap-1.5 text-xs text-muted-foreground tabular-nums" title={lockedTitle(work)}>
          <LoaderCircle className="h-3.5 w-3.5 shrink-0 animate-spin text-primary" aria-hidden />
          {RUNNING_TEXT[work.kind]}
          {percent === null ? "…" : ` ${percent} %`}
        </span>
      );
    }
    case "failed":
      return (
        <span className="flex items-center gap-1.5 text-xs text-destructive" title={work.error ?? undefined}>
          <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
          {FAILED_TEXT[work.kind]} {work.interrupted ? "interrupted" : "failed"}
        </span>
      );
    case "done":
      return (
        <span className="flex items-center gap-1.5 text-xs text-success" title={doneTitle(work)}>
          <CircleCheck className="h-3.5 w-3.5 shrink-0" aria-hidden />
          {work.inPlace ? "Done · edited in place" : "Done"}
          {work.record !== null && work.record.differences.length > 0 && (
            <span className="text-warning">· differs from the plan</span>
          )}
          {work.record !== null && work.record.warnings !== null && (
            <span className="text-warning">· with warnings</span>
          )}
        </span>
      );
  }
}

const HEADER_ICON = "size-6 shrink-0 p-0 has-[>svg]:px-0 [&_svg:not([class*='size-'])]:size-3.5";

/**
 * Small buttons behind the state line in the details (D125), in place of the notice that pushed
 * the tracks down: Cancel while it waits or runs, Copy and Retry after a failure, Show in folder
 * once done. A running Quick-Edit has no Cancel: stopping mkvpropedit while it writes could
 * damage the file (D28).
 */
export function FileWorkActions({
  work,
  onCancel,
  onRetry,
  onReveal,
}: {
  work: FileWork_Serialize;
  onCancel: (id: number) => void;
  onRetry: (id: number) => void;
  onReveal: () => void;
}) {
  switch (work.state) {
    case "waiting":
    case "running":
      if (work.kind === "quickEdit" && work.state === "running") return null;
      return (
        <Button
          size="sm"
          variant="ghost"
          className={HEADER_ICON}
          title="Cancel"
          aria-label={CANCEL_TEXT[work.kind]}
          onClick={() => onCancel(work.job)}
        >
          <X aria-hidden />
        </Button>
      );
    case "failed":
      return (
        <>
          {work.error && <CopyButton text={work.error} label="Copy the error" iconOnly className={cn(HEADER_ICON, "my-0")} />}
          <Button
            size="sm"
            variant="ghost"
            className={HEADER_ICON}
            title="Retry"
            aria-label="Retry"
            onClick={() => onRetry(work.job)}
          >
            <RotateCcw aria-hidden />
          </Button>
        </>
      );
    case "done":
      if (work.record === null) return null;
      return (
        <Button
          size="sm"
          variant="ghost"
          className={HEADER_ICON}
          title="Show in folder"
          aria-label="Show in folder"
          onClick={onReveal}
        >
          <FolderOpen aria-hidden />
        </Button>
      );
  }
}

/**
 * "Edit in place" (Quick-Edit, D28): asks first in the same row, since it writes into the
 * original file. When the proposal cannot be written in place, the button looks off and its
 * tooltip says why (D28 addendum 2026-11-25): `aria-disabled`, not `disabled`, since a disabled button takes no
 * pointer (`disabled:pointer-events-none`) and so would never show its tooltip. While a remux
 * runs it is disabled for real; the state line beside the title says why (D125).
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
    const off = blockedProps(
      blocked ? why : null,
      label,
      "Write the names, languages and flags into the original file (mkvpropedit)",
      "outline",
    );
    return (
      <Button
        size="sm"
        variant="outline"
        {...off}
        className={cn("shrink-0", off.className)}
        disabled={!blocked && (disabled || count === 0)}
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
