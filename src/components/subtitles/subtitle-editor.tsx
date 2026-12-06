import type { KeyboardEvent, MouseEvent, ReactNode } from "react";
import { ChevronLeft, ChevronRight, Ellipsis, Eye, Undo2 } from "lucide-react";
import { Button } from "@/components/ui/button";
import { DropdownMenu, DropdownMenuContent, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import { DropdownMenuEntries, type MenuEntry } from "@/components/ui/menu-entries";
import type { BatchRow, EditorTab, RowStatus } from "@/lib/subtitle-batch";
import type { AudioChoice } from "@/lib/subtitle-sync";
import { MOUSE_BACK, MOUSE_FORWARD } from "@/lib/mouse";
import { blockedProps } from "@/lib/blocked";
import { cn } from "@/lib/utils";
import { OWN_MOUSE_HISTORY, overlayOpen } from "@/hooks/use-mouse-history";
import { StatusCell } from "./status-cell";

const TABS: { value: EditorTab; label: string }[] = [
  { value: "timing", label: "Timing" },
  { value: "hi", label: "Remove HI" },
];

const tabId = (tab: EditorTab) => `subtitle-editor-tab-${tab}`;
const PANEL_ID = "subtitle-editor-panel";

/** Where Esc belongs to something else: a field, an open menu, popover or dialog. */
const ESC_TAKEN = "input, textarea, select, [role='menu'], [role='dialog'], [data-radix-popper-content-wrapper]";

/**
 * The editor of one subtitle in the Subtitles tab (D108): what is done to one subtitle by looking
 * at it (its cues, moving its lines by hand, its HI removal), apart from the list, which processes
 * many. Opened with "Edit" or a double-click on a row; "‹ All subtitles", Esc or the mouse's back
 * button goes back (not over mpv's picture, which takes the mouse itself), "‹ ›"
 * goes to the subtitle before or after without the list. The parts are the tab's: the cue list
 * (`cues`) and Manual sync (`timing`) as they were, so the state stays where it was.
 */
export function SubtitleEditor({
  row,
  status,
  place,
  onPrevious,
  onNext,
  onBack,
  tab,
  onTab,
  audio,
  restoreBlocked,
  onRestore,
  menu,
  hi,
  cues,
  timing,
}: {
  row: BatchRow;
  status: RowStatus;
  /** This subtitle's place in the list, from 1. */
  place: { index: number; count: number };
  /** null at either end of the list. */
  onPrevious: (() => void) | null;
  onNext: (() => void) | null;
  onBack: () => void;
  tab: EditorTab;
  onTab: (tab: EditorTab) => void;
  /** The audio track of the row, the same value as the list's column (D100). */
  audio: { choices: AudioChoice[]; value: number | null; disabled: boolean; onChange: (id: number) => void };
  restoreBlocked: string | null;
  onRestore: () => void;
  /** The row's menu, as in the list (D94). */
  menu: MenuEntry[];
  hi: {
    /** The rules at a glance, "5 of 9 rules"; null while read. */
    rules: string | null;
    /** How many cues the rules change; undefined or null while not counted. */
    count: number | null | undefined;
    countError: string | null;
    /** Why there is nothing to preview (no SRT, copy missing); null when there is. */
    blocked: string | null;
    onPreview: () => void;
  };
  cues: ReactNode;
  timing: ReactNode;
}) {
  function onKeyDown(event: KeyboardEvent<HTMLElement>) {
    if (event.key !== "Escape" || event.defaultPrevented) return;
    if (event.target instanceof Element && event.target.closest(ESC_TAKEN) !== null) return;
    event.preventDefault();
    onBack();
  }

  // The side buttons are the editor's here, not the app's links (D80): back leads to the list.
  const side = (event: MouseEvent<HTMLElement>) => event.button === MOUSE_BACK || event.button === MOUSE_FORWARD;
  function onMouseDown(event: MouseEvent<HTMLElement>) {
    // Without this the webview might take the button as its own back or forward.
    if (side(event)) event.preventDefault();
  }
  function onMouseUp(event: MouseEvent<HTMLElement>) {
    if (!side(event)) return;
    event.preventDefault();
    if (event.button === MOUSE_BACK && !overlayOpen()) onBack();
  }

  function tabKey(event: KeyboardEvent<HTMLDivElement>) {
    const step = event.key === "ArrowRight" ? 1 : event.key === "ArrowLeft" ? -1 : 0;
    if (step === 0) return;
    event.preventDefault();
    const at = TABS.findIndex((t) => t.value === tab);
    const next = TABS[(at + step + TABS.length) % TABS.length].value;
    onTab(next);
    document.getElementById(tabId(next))?.focus();
  }

  const hiCount = hi.count ?? null;
  const hiText =
    hi.blocked ??
    (hi.countError !== null
      ? `The changes could not be counted: ${hi.countError}`
      : hiCount === null
        ? "Counting the changes…"
        : hiCount === 0
          ? "The HI rules change nothing in this subtitle."
          : `The HI rules change ${hiCount} ${hiCount === 1 ? "cue" : "cues"} of this subtitle.`);

  return (
    <section
      aria-label={`Editing ${row.fileName}`}
      className="flex min-h-0 min-w-0 flex-1 flex-col"
      onKeyDown={onKeyDown}
      {...{ [OWN_MOUSE_HISTORY]: "" }}
      onMouseDown={onMouseDown}
      onMouseUp={onMouseUp}
    >
      <header className="flex shrink-0 flex-wrap items-center gap-2 border-b px-4 py-2">
        {/* Focused on opening: the "Edit" button that opened it is gone, and Esc needs the focus in here. */}
        <Button size="sm" variant="ghost" autoFocus onClick={onBack} title="Back to the list of subtitles (Esc, mouse back button)">
          <ChevronLeft aria-hidden />
          All subtitles
        </Button>
        <div className="mx-1 h-5 w-px bg-border" aria-hidden />
        <div className="flex min-w-0 flex-col">
          <span className="flex min-w-0 items-center gap-1.5">
            <h2 className="truncate font-mono text-xs font-semibold" title={row.fileName}>
              {row.fileName}
            </h2>
            {row.language && (
              <span className="shrink-0 rounded-sm border px-1 text-2xs uppercase leading-4 text-muted-foreground">
                {row.language}
              </span>
            )}
          </span>
          <span className="truncate text-2xs text-muted-foreground" title={row.videoName ?? row.savedTo ?? undefined}>
            {row.videoName === null ? "without a video" : `in ${row.videoName}`}
            {row.cues !== null && ` · ${row.cues} cues`} · Muxo&apos;s copy, your file stays as it is
          </span>
        </div>
        <label className="ml-2 flex items-center gap-1.5 text-xs text-muted-foreground">
          Audio
          {audio.choices.length > 0 ? (
            <select
              className="h-7 w-48 rounded-md border bg-background px-1.5 text-xs text-foreground focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-50"
              value={audio.value === null ? "" : String(audio.value)}
              disabled={audio.disabled}
              title="Used for the sync and for playing in mpv"
              onChange={(e) => audio.onChange(Number(e.target.value))}
            >
              {audio.choices.map((c) => (
                <option key={c.id} value={String(c.id)}>
                  {c.label}
                </option>
              ))}
            </select>
          ) : (
            <span title={row.videoName === null ? "No video" : "The video has no audio track"}>—</span>
          )}
        </label>
        <div className="ml-auto flex min-w-0 items-center gap-2">
          <div className="w-64 min-w-0 text-xs">
            <StatusCell status={status} />
          </div>
          <div className="mx-1 h-5 w-px bg-border" aria-hidden />
          <Button
            size="icon-sm"
            variant="ghost"
            aria-label="Previous subtitle"
            title="Previous subtitle"
            disabled={onPrevious === null}
            onClick={() => onPrevious?.()}
          >
            <ChevronLeft />
          </Button>
          <span className="text-xs tabular-nums text-muted-foreground">
            {place.index} of {place.count}
          </span>
          <Button
            size="icon-sm"
            variant="ghost"
            aria-label="Next subtitle"
            title="Next subtitle"
            disabled={onNext === null}
            onClick={() => onNext?.()}
          >
            <ChevronRight />
          </Button>
          <Button
            size="sm"
            variant="outline"
            // Blocked with its reason in the tooltip (style guide §7), not `disabled`.
            {...blockedProps(restoreBlocked, "Restore original", "Puts the subtitle back as it was added", "outline")}
            onClick={() => {
              if (restoreBlocked === null) onRestore();
            }}
          >
            <Undo2 aria-hidden />
            Restore original
          </Button>
          <DropdownMenu>
            <DropdownMenuTrigger asChild>
              <Button size="icon-sm" variant="ghost" aria-label={`More for ${row.fileName}`}>
                <Ellipsis aria-hidden />
              </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end" className="min-w-52">
              <DropdownMenuEntries entries={menu} />
            </DropdownMenuContent>
          </DropdownMenu>
        </div>
      </header>

      <div role="tablist" aria-label="Work on this subtitle" className="flex shrink-0 items-stretch border-b px-4" onKeyDown={tabKey}>
        {TABS.map((t) => {
          const selected = t.value === tab;
          return (
            <button
              key={t.value}
              type="button"
              role="tab"
              id={tabId(t.value)}
              aria-selected={selected}
              aria-controls={PANEL_ID}
              tabIndex={selected ? 0 : -1}
              onClick={() => onTab(t.value)}
              className={cn(
                "flex h-9 items-center gap-1.5 border-b-2 px-3 text-sm font-medium transition-colors outline-hidden focus-visible:ring-[3px] focus-visible:ring-inset focus-visible:ring-ring/50",
                selected ? "border-primary text-primary" : "border-transparent text-muted-foreground hover:text-foreground",
              )}
            >
              {t.label}
              {t.value === "hi" && hiCount !== null && hiCount > 0 && (
                <span className="rounded-pill bg-muted px-1.5 text-2xs tabular-nums text-muted-foreground">
                  {hiCount} {hiCount === 1 ? "cue" : "cues"}
                </span>
              )}
            </button>
          );
        })}
      </div>

      <div className="flex min-h-0 flex-1">
        {cues}
        <div
          id={PANEL_ID}
          role="tabpanel"
          aria-labelledby={tabId(tab)}
          className="relative min-h-0 min-w-0 flex-1 overflow-y-auto p-4 [scrollbar-gutter:stable]"
        >
          {tab === "timing" ? (
            timing
          ) : (
            <div className="flex max-w-xl flex-col items-start gap-3">
              <p className={cn("text-sm", hi.countError !== null && "text-destructive")}>{hiText}</p>
              {hi.rules !== null && <p className="text-xs text-muted-foreground">Rules: {hi.rules}.</p>}
              <Button size="sm" variant="outline" disabled={hi.blocked !== null} onClick={hi.onPreview}>
                <Eye aria-hidden />
                Preview HI removal…
              </Button>
              <p className="text-xs text-muted-foreground">
                The preview shows each change; removing HI works on Muxo&apos;s copy, and “Restore original” undoes it.
                {row.videoName === null &&
                  " Without a video, Process saves the result next to the file as name.no-hi.srt; a file of yours is never overwritten."}
              </p>
            </div>
          )}
        </div>
      </div>
    </section>
  );
}
