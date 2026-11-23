import { Folder } from "lucide-react";
import type { EntryKind, FolderEntry } from "@/bindings";
import { appDragSource } from "@/lib/app-drag-source";
import type { DragItem } from "@/lib/app-drag";
import { extensionLabel, formatSize, splitForMiddleTruncation } from "@/lib/folder-sidebar";
import type { Modifiers } from "@/lib/selection";
import { cn } from "@/lib/utils";

// Taken over from MKV Track Worker (folder-sidebar/folder-entry-row.tsx), with Muxo's row styles
// (file list). Folders, videos and subtitles can be dragged into the app (D43).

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
  onOpen: () => void;
  /** What a drag from this row carries: the whole selection if the row belongs to it (D43). */
  getDragItems: () => DragItem[];
};

const DRAGGABLE: ReadonlySet<EntryKind> = new Set(["directory", "video", "subtitle"]);

export function FolderEntryRow({ entry, optionId, current, selected, onSelect, onOpen, getDragItems }: FolderEntryRowProps) {
  // In-app dragging, not the native drag and drop: a native drop got lost on a quick release (D43).
  const dragSource = DRAGGABLE.has(entry.kind) ? appDragSource(getDragItems) : null;
  const { head, tail } = splitForMiddleTruncation(entry.name);
  // Archives open in a later part (D37); other files are only shown.
  const dimmed = entry.kind === "archive" || entry.kind === "other";
  return (
    <div
      id={optionId}
      role="option"
      aria-selected={selected}
      title={entry.name}
      onPointerDown={dragSource?.onPointerDown}
      onClick={(e) => onSelect({ ctrl: e.ctrlKey || e.metaKey, shift: e.shiftKey })}
      // Keeps Shift+click from selecting text.
      onMouseDown={(e) => e.shiftKey && e.preventDefault()}
      onDoubleClick={() => entry.kind === "directory" && onOpen()}
      className={cn(
        "flex min-w-0 items-center gap-1.5 rounded-md border border-transparent px-1.5 py-1 text-xs select-none",
        selected ? "bg-primary/10 hover:bg-primary/15" : "hover:bg-accent",
        current && "border-primary/50",
        entry.kind === "directory" ? "cursor-pointer" : dragSource ? "cursor-grab" : "cursor-default",
        dimmed && "opacity-60",
      )}
    >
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
      {entry.kind !== "directory" && (
        <span className="shrink-0 text-muted-foreground tabular-nums">{formatSize(entry.size)}</span>
      )}
    </div>
  );
}
