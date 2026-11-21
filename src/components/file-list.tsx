import { useEffect, useState, type KeyboardEvent } from "react";
import { CircleAlert, CircleCheck, FileQuestion, LoaderCircle } from "lucide-react";
import type { FileStatus_Serialize, LibraryFile_Serialize } from "@/bindings";
import { cn } from "@/lib/utils";

/** How long the first Delete press waits for the second one. */
const DELETE_CONFIRM_MS = 3000;

type FileListProps = {
  files: LibraryFile_Serialize[];
  selectedPath: string | null;
  onSelect: (path: string) => void;
  onRemove: (path: string) => void;
};

/**
 * The added files with their analysis status (icon plus word, not colour alone). Delete removes a
 * file from the list after a second press, as in the old app.
 */
export function FileList({ files, selectedPath, onSelect, onRemove }: FileListProps) {
  // The file the first Delete press was on; a second press on it removes it.
  const [armed, setArmed] = useState<string | null>(null);

  useEffect(() => {
    if (armed === null) return;
    const timer = window.setTimeout(() => setArmed(null), DELETE_CONFIRM_MS);
    return () => window.clearTimeout(timer);
  }, [armed]);

  function onKeyDown(event: KeyboardEvent, path: string) {
    if (event.key !== "Delete") return;
    event.preventDefault();
    if (armed === path) {
      setArmed(null);
      onRemove(path);
    } else {
      setArmed(path);
    }
  }

  if (files.length === 0) {
    return (
      <p className="flex flex-col items-center gap-2 px-4 py-10 text-center text-sm text-muted-foreground">
        No files yet. Add files or a folder, or drop them onto the window.
      </p>
    );
  }

  return (
    <ul className="flex flex-col gap-0.5 p-2" aria-label="Files">
      {files.map((file) => {
        const selected = file.path === selectedPath;
        return (
          <li key={file.path}>
            <button
              type="button"
              onClick={() => onSelect(file.path)}
              onKeyDown={(event) => onKeyDown(event, file.path)}
              onBlur={() => setArmed((current) => (current === file.path ? null : current))}
              aria-current={selected ? "true" : undefined}
              aria-keyshortcuts="Delete"
              title={file.path}
              className={cn(
                "flex w-full flex-col gap-0.5 rounded-md border border-transparent px-2.5 py-2 text-left transition-colors",
                "hover:bg-accent focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring",
                selected && "border-primary/50 bg-primary/10 hover:bg-primary/15",
              )}
            >
              <span className="truncate text-sm font-semibold">{file.name}</span>
              {armed === file.path ? (
                <span className="text-xs font-medium text-destructive" aria-live="assertive">
                  Press Delete again to remove from the list
                </span>
              ) : (
                <FileStatusLine status={file.status} />
              )}
            </button>
          </li>
        );
      })}
    </ul>
  );
}

function FileStatusLine({ status }: { status: FileStatus_Serialize }) {
  switch (status.status) {
    case "pending":
      return (
        <span className="flex items-center gap-1.5 text-xs text-muted-foreground">
          <LoaderCircle className="h-3.5 w-3.5 shrink-0 animate-spin text-primary" aria-hidden />
          Analysing…
        </span>
      );
    case "ready":
      return (
        <span className="flex items-center gap-1.5 text-xs text-muted-foreground tabular-nums">
          <CircleCheck className="h-3.5 w-3.5 shrink-0 text-success" aria-hidden />
          {status.tracks.length} {status.tracks.length === 1 ? "track" : "tracks"}
        </span>
      );
    case "failed":
      return (
        <span className="flex items-center gap-1.5 text-xs text-destructive" title={status.error.message}>
          <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
          Failed
        </span>
      );
    case "missing":
      return (
        <span className="flex items-center gap-1.5 text-xs text-warning">
          <FileQuestion className="h-3.5 w-3.5 shrink-0" aria-hidden />
          Missing
        </span>
      );
  }
}
