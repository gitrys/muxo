import type { MouseEvent } from "react";
import { ChevronRight, Ellipsis, Eye, TriangleAlert } from "lucide-react";
import type { LibraryFile_Serialize } from "@/bindings";
import { StatusCell } from "@/components/subtitles/status-cell";
import { CHECKBOX } from "@/components/tri-box";
import { Button } from "@/components/ui/button";
import { DropdownMenu, DropdownMenuContent, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import { DropdownMenuEntries, type MenuEntry } from "@/components/ui/menu-entries";
import { blockedProps } from "@/lib/blocked";
import { ROW_HOVER, ROW_SELECTED } from "@/lib/selection-styles";
import {
  blockedReason,
  isActiveJob,
  NO_VIDEO_SYNC,
  rowAudio,
  type BatchRow,
  type RowIntent,
  type rowStatus,
} from "@/lib/subtitle-batch";
import { audioChoices } from "@/lib/subtitle-sync";
import { cn } from "@/lib/utils";

/** The columns with a checkbox per row. */
export type TickColumn = "selected" | "hi" | "sync";

/**
 * Opens the HI preview of a row (D75); a dot in the warning colour when the current rules would
 * change cues there, with the number in the label (not by colour alone).
 */
function HiPreviewButton({
  count,
  countError,
  name,
  onOpen,
}: {
  count: number | null | undefined;
  /** Why the changes could not be counted; then the missing dot means nothing. */
  countError: string | null;
  name: string;
  onOpen: () => void;
}) {
  const changes = count ?? 0;
  const label =
    countError !== null
      ? `Preview the HI removal of ${name} (the changes could not be counted: ${countError})`
      : count === undefined || count === null
      ? `Preview the HI removal of ${name}`
      : changes === 0
        ? `Preview the HI removal of ${name}: the rules change nothing`
        : `Preview the HI removal of ${name}: the rules change ${changes} ${changes === 1 ? "cue" : "cues"}`;
  return (
    <Button size="sm" variant="ghost" className="relative h-6 w-6 p-0" aria-label={label} title={label} onClick={onOpen}>
      <Eye className="size-3.5" aria-hidden />
      {changes > 0 && <span className="absolute top-0.5 right-0.5 h-1.5 w-1.5 rounded-full bg-warning" aria-hidden />}
    </Button>
  );
}

/** One subtitle in the table of the Subtitles tab (D74): its ticks, audio track, status and actions. */
export function SubtitleRow({
  row,
  file,
  intent,
  status,
  selected,
  locked,
  engineBlocked,
  hiCount,
  hiCountError,
  menu,
  onTick,
  onSelect,
  onAudio,
  onPreview,
  onProcess,
  onEdit,
}: {
  row: BatchRow;
  /** Its video; none for a subtitle without one (D116). */
  file: LibraryFile_Serialize | undefined;
  /** What is ticked, and the audio track chosen. */
  intent: RowIntent;
  status: ReturnType<typeof rowStatus>;
  selected: boolean;
  /** The video waits for or is in a remux. */
  locked: boolean;
  /** Why the chosen engine cannot sync, else null. */
  engineBlocked: string | null;
  /** How many cues the HI rules would change, and why they could not be counted. */
  hiCount: number | null | undefined;
  hiCountError: string | null;
  /** What "⋯" offers. */
  menu: MenuEntry[];
  /** A click on one of its checkboxes; Shift ranges are the table's. */
  onTick: (column: TickColumn, on: boolean, event: MouseEvent<HTMLInputElement>) => void;
  onSelect: (on: boolean) => void;
  onAudio: (trackId: number) => void;
  onPreview: () => void;
  onProcess: () => void;
  /** Opens it in the editor (D108). */
  onEdit: () => void;
}) {
  const choices = file === undefined ? [] : audioChoices(file);
  const audio = rowAudio(file, row.trackId, intent);
  const active = status.job !== null && isActiveJob(status.job);
  const blocked = locked ? "The video waits for or is in a remux, Quick-Edit or audio merge." : blockedReason(row, intent, audio);
  const rowDisabled = active || !row.srt || row.missing;
  const processWhy = active
    ? "Waiting or running"
    : !(intent.hi || intent.sync)
      ? "Tick Remove HI or Sync first"
      : (blocked ?? (intent.sync ? engineBlocked : null));
  const canProcess = processWhy === null;
  return (
    <tr
      data-row-key={row.key}
      // A double-click on the row, not on one of its controls, opens it in the editor (D108).
      onDoubleClick={(e) => {
        if (!(e.target instanceof Element) || e.target.closest("button, input, select, a, [role='menuitem']") === null) {
          onEdit();
        }
      }}
      // Ctrl+click (⌘ on a Mac) on the row adds it to the selection or takes it out (W3, D209), as
      // the checkbox does; two of one video can then be compared from the menu.
      onClick={(e) => {
        if (!(e.ctrlKey || e.metaKey)) return;
        if (e.target instanceof Element && e.target.closest("button, input, select, a, [role='menuitem']") !== null) return;
        onSelect(!selected);
      }}
      onMouseDown={(e) => (e.ctrlKey || e.metaKey) && e.preventDefault()}
      className={cn("border-b", selected ? ROW_SELECTED : ROW_HOVER)}
    >
      <td className="px-2 py-1.5">
        <input
          type="checkbox"
          className={CHECKBOX}
          aria-label={`Select ${row.fileName}`}
          checked={selected}
          onClick={(e) => onTick("selected", e.currentTarget.checked, e)}
          onChange={() => {}}
        />
      </td>
      <td className="min-w-0 px-2 py-1.5">
        <div className="flex min-w-0 items-center gap-1.5">
          <span
            className="truncate font-mono text-2xs"
            title={`${row.fileName}\nDouble-click the row: open it`}
          >
            {row.fileName}
          </span>
          {row.language && (
            <span className="shrink-0 rounded-sm border px-1 text-2xs uppercase leading-4 text-muted-foreground">
              {row.language}
            </span>
          )}
        </div>
        {(row.missing || !row.srt) && (
          <span className="flex items-center gap-1 text-2xs text-warning">
            <TriangleAlert className="h-3 w-3" aria-hidden />
            {row.missing ? "Muxo's copy is missing" : "Not SRT: play and remove only"}
          </span>
        )}
      </td>
      <td className="min-w-0 px-2 py-1.5">
        {row.videoName === null ? (
          <span
            className="block truncate italic text-muted-foreground"
            title={`Not added to a video: Process removes its HI and saves it next to the file as name.no-hi.srt${row.savedTo === null ? "" : `
Last saved: ${row.savedTo}`}`}
          >
            No video
          </span>
        ) : (
          <span className="block truncate" title={row.videoName}>
            {row.videoName}
          </span>
        )}
      </td>
      <td className="px-2 py-1.5">
        {choices.length > 0 ? (
          <select
            aria-label={`Audio track for ${row.fileName}`}
            className="h-7 w-full rounded-md border bg-background px-1.5 text-xs focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-50"
            value={audio === null ? "" : String(audio)}
            disabled={rowDisabled}
            onChange={(e) => onAudio(Number(e.target.value))}
          >
            {choices.map((c) => (
              <option key={c.id} value={String(c.id)}>
                {c.label}
              </option>
            ))}
          </select>
        ) : (
          <span
            className="text-muted-foreground"
            title={row.videoName === null ? "No video" : "The video has no audio track"}
          >
            —
          </span>
        )}
      </td>
      <td className="px-2 py-1.5">
        <span className="flex items-center gap-1.5">
          <input
            type="checkbox"
            className={CHECKBOX}
            aria-label={`Remove HI from ${row.fileName}`}
            title={!row.srt || row.missing ? (blockedReason(row, intent, audio) ?? undefined) : undefined}
            checked={intent.hi}
            disabled={rowDisabled}
            onClick={(e) => onTick("hi", e.currentTarget.checked, e)}
            onChange={() => {}}
          />
          {row.srt && !row.missing && (
            <HiPreviewButton
              count={hiCount}
              countError={hiCountError}
              name={row.fileName}
              onOpen={onPreview}
            />
          )}
        </span>
      </td>
      <td className="px-2 py-1.5">
        <input
          type="checkbox"
          className={CHECKBOX}
          aria-label={`Sync ${row.fileName}`}
          title={
            row.videoName === null
              ? NO_VIDEO_SYNC
              : !row.srt || row.missing
                ? (blockedReason(row, intent, audio) ?? undefined)
                : undefined
          }
          checked={intent.sync}
          disabled={rowDisabled || row.videoName === null}
          onClick={(e) => onTick("sync", e.currentTarget.checked, e)}
          onChange={() => {}}
        />
      </td>
      <td className="min-w-0 px-2 py-1.5">
        <StatusCell status={status} />
      </td>
      <td className="px-2 py-1.5">
        <div className="flex items-center justify-end gap-1">
          {(() => {
            // Blocked with its reason in the tooltip (style guide §7), not `disabled`.
            const blocked = blockedProps(processWhy, "Process", "Process this subtitle", "outline");
            return (
              <Button
                size="sm"
                variant="outline"
                {...blocked}
                className={cn("h-6 px-2 text-xs", blocked.className)}
                onClick={() => {
                  if (canProcess) onProcess();
                }}
              >
                Process
              </Button>
            );
          })()}
          <Button
            size="sm"
            variant="outline"
            className="h-6 gap-0.5 px-2 text-xs"
            title="Open this subtitle: its cues, timing by hand, HI preview"
            onClick={onEdit}
          >
            Edit
            <ChevronRight className="size-3.5" aria-hidden />
          </Button>
          <DropdownMenu>
            <DropdownMenuTrigger asChild>
              <Button size="sm" variant="ghost" className="h-6 w-6 p-0" aria-label={`More for ${row.fileName}`}>
                <Ellipsis className="size-3.5" aria-hidden />
              </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end" className="min-w-52">
              <DropdownMenuEntries entries={menu} />
            </DropdownMenuContent>
          </DropdownMenu>
        </div>
      </td>
    </tr>
  );
}
