import { Check, CheckCheck, Folder, ListChecks } from "lucide-react";
import type { EntryKind, FolderEntry } from "@/bindings";
import { appDragSource } from "@/lib/app-drag-source";
import type { DragItem } from "@/lib/app-drag";
import { archiveHint, extensionLabel, formatSize, opensLikeFolder, splitForMiddleTruncation } from "@/lib/folder-sidebar";
import type { EntryStatus } from "@/lib/sidebar-status";
import type { Modifiers } from "@/lib/selection";
import { subtitleChips } from "@/lib/sidebar-subtitles";
import { cn } from "@/lib/utils";

// Taken over from MKV Track Worker (folder-sidebar/folder-entry-row.tsx), with Muxo's row styles
// (file list). Folders, videos and subtitles can be dragged into the app (D43); subtitles show
// the chips of their name and whether they fit the open file (D44).

/** Tints from the chart tokens; the label text carries the meaning, the color only helps scanning. */
const KIND_LABEL_CLASS: Record<Exclude<EntryKind, "directory">, string> = {
  subtitle: "bg-chart-2/20 text-foreground",
  archive: "bg-chart-4/25 text-foreground",
  video: "bg-chart-3/20 text-foreground",
  other: "bg-muted text-muted-foreground",
};

type FolderEntryRowProps = {
  entry: FolderEntry;
  optionId: string;
  /** The row the keyboard is on. */
  current: boolean;
  selected: boolean;
  onSelect: (mods: Modifiers) => void;
  /** Double-click: a folder opens, a video goes into the list (D44). */
  onOpen: () => void;
  /** What a drag from this row carries: the whole selection if the row belongs to it (D43). */
  getDragItems: () => DragItem[];
  /** A subtitle that surely belongs to the file open in the details (D44). */
  fitsOpenFile?: boolean;
  /** In the list, done, or already added (D55); null without. */
  status?: EntryStatus | null;
  /** The row lies inside an archive (D59): only subtitles can be dragged. */
  inArchive?: boolean;
  /** 7-Zip is there: RAR and 7z open (D61). */
  sevenZip?: boolean;
};

/** One mark per status, told apart by the symbol, not only the colour (D55). */
const STATUS_MARK: Record<EntryStatus["kind"], { icon: typeof Check; className: string }> = {
  listed: { icon: ListChecks, className: "text-muted-foreground" },
  done: { icon: CheckCheck, className: "text-success" },
  added: { icon: Check, className: "text-primary" },
};

const DRAGGABLE: ReadonlySet<EntryKind> = new Set(["directory", "video", "subtitle"]);

const FITS_HINT = "Fits the file open on the right · Alt+Enter adds it there";

/** Created or changed since the folder was last left (D56). */
const NEW_HINT = "New since your last visit";

export function FolderEntryRow({
  entry,
  optionId,
  current,
  selected,
  onSelect,
  onOpen,
  getDragItems,
  fitsOpenFile = false,
  status = null,
  inArchive = false,
  sevenZip = false,
}: FolderEntryRowProps) {
  // In-app dragging, not the native drag and drop: a native drop got lost on a quick release (D43).
  const draggable = inArchive ? entry.kind === "subtitle" : DRAGGABLE.has(entry.kind);
  const dragSource = draggable ? appDragSource(getDragItems) : null;
  const opens = opensLikeFolder(entry, sevenZip);
  const { head, tail } = splitForMiddleTruncation(entry.name);
  const chips = subtitleChips(entry.subtitle);
  // ZIP archives open like folders (D59); RAR, 7z and other files are only shown.
  const dimmed = (entry.kind === "archive" && !opens) || entry.kind === "other";
  const notes = [entry.isNew && NEW_HINT, fitsOpenFile && "fits the open file", status?.text].filter(Boolean);
  const Mark = status === null ? null : STATUS_MARK[status.kind].icon;
  return (
    <div
      id={optionId}
      role="option"
      aria-selected={selected}
      aria-label={notes.length > 0 ? `${entry.name} (${notes.join("; ")})` : undefined}
      title={[entry.name, ...chips.hidden, entry.isNew && NEW_HINT, status?.text, fitsOpenFile && FITS_HINT, archiveHint(entry, sevenZip)]
        .filter(Boolean)
        .join("\n")}
      onPointerDown={dragSource?.onPointerDown}
      onClick={(e) => onSelect({ ctrl: e.ctrlKey || e.metaKey, shift: e.shiftKey })}
      // Keeps Shift+click from selecting text.
      onMouseDown={(e) => e.shiftKey && e.preventDefault()}
      onDoubleClick={() => (opens || entry.kind === "video") && onOpen()}
      className={cn(
        "flex min-w-0 items-center gap-1.5 rounded-md border border-transparent px-1.5 py-1 text-xs select-none",
        selected ? "bg-primary/10 hover:bg-primary/15" : "hover:bg-accent",
        current && "border-primary/50",
        opens ? "cursor-pointer" : dragSource ? "cursor-grab" : "cursor-default",
        dimmed && "opacity-60",
      )}
    >
      {/* "New since your last visit" (D56), as in the old app; its place stays empty otherwise,
          so the names stay in line. */}
      <span
        aria-hidden
        className={cn("h-1.5 w-1.5 shrink-0 rounded-full", entry.isNew ? "bg-primary" : "bg-transparent")}
      />
      {entry.kind === "directory" ? (
        <span className="flex w-8 shrink-0 justify-center" aria-hidden>
          <Folder className="h-3.5 w-3.5 text-muted-foreground" />
        </span>
      ) : (
        <span
          aria-hidden
          className={cn(
            "w-8 shrink-0 rounded px-0.5 text-center font-mono text-2xs leading-4 font-medium",
            KIND_LABEL_CLASS[entry.kind],
          )}
        >
          {extensionLabel(entry.name)}
        </span>
      )}
      <span className="flex min-w-0 flex-1">
        {head && <span className="min-w-0 truncate">{head}</span>}
        <span className="shrink-0 whitespace-pre">{tail}</span>
      </span>
      {fitsOpenFile && (
        <span aria-hidden className="shrink-0 rounded-sm border border-primary/50 px-1 text-2xs leading-4 text-primary">
          fits
        </span>
      )}
      {chips.shown.map((chip) => (
        <span key={chip} aria-hidden className="shrink-0 rounded-sm border px-1 text-2xs leading-4 text-muted-foreground">
          {chip}
        </span>
      ))}
      {status !== null && Mark !== null && (
        <Mark className={cn("h-3.5 w-3.5 shrink-0", STATUS_MARK[status.kind].className)} aria-hidden />
      )}
      {entry.kind !== "directory" && (
        <span className="shrink-0 text-muted-foreground tabular-nums">{formatSize(entry.size)}</span>
      )}
    </div>
  );
}
