import {
  Captions,
  ChevronsDownUp,
  ChevronsUpDown,
  FilePen,
  FolderOpen,
  Globe,
  RefreshCw,
  RotateCcw,
  Search,
  Shuffle,
  Trash2,
} from "lucide-react";
import type { LibraryFile_Serialize } from "@/bindings";
import type { Work } from "@/lib/work";
import { Button } from "@/components/ui/button";
import { ContextMenuContent, ContextMenuItem, ContextMenuSeparator } from "@/components/ui/context-menu";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import { afterMenuCloses, countSuffix, fileMenu, removeFilesQuestion } from "@/lib/file-menu";
import { NameList } from "@/components/name-list";

/** How many file names the Edit-in-place question lists before "and N more". */
const MAX_NAMES = 8;

/** What the right-click menu of the file list can do (D52); the app wires it to the commands. */
export type FileMenuActions = {
  remux: (paths: string[]) => void;
  /** Asks first while Ask before removing is on (`RemoveFilesDialog`, D118), then removes. */  /** Asks first (`QuickEditDialog`), then writes into these files. */
  quickEdit: (paths: string[]) => void;
  reanalyze: (paths: string[]) => void;
  /** Takes back the changes by hand of these files. */
  revert: (paths: string[]) => void;
  /** Removes from the list, after `RemoveFilesDialog` while Ask before removing is on (D118). */
  remove: (paths: string[]) => void;
  /** Opens the original-language dialog for these files. */
  originalLanguage: (paths: string[]) => void;
  reveal: (path: string) => void;
  addSubtitle: (path: string) => void;
  /** Opens the Online subtitles tab with this file (D71). */
  searchOnline: (path: string) => void;
  /** Chooses subtitle files, then assigns them to the episodes of this season (D60). */
  addSubtitlesToSeason: (seasonId: string) => void;
  /** Opens the Online subtitles tab with one search for the whole season (D169). */
  searchSeasonOnline: (seasonId: string) => void;
};

/** Expands or collapses the series of a heading in the list; an entry that would change nothing is off. */
export type SeriesTreeActions = {
  canExpand: boolean;
  canCollapse: boolean;
  /** Opens the series and all its seasons. */
  expand: () => void;
  /** Closes all its seasons and keeps the series open, so only the seasons show. */
  collapse: () => void;
};

/**
 * The entries of the right-click menu for `files` (D52), as in the old app (`queue-row-menu.tsx`):
 * for one file adding a subtitle and showing it in its folder, then for all of them the original
 * language, taking back the changes, remux, edit in place, re-analyse and removing from the list.
 * An entry acts on the files it can (the count says how many) and is off when none can.
 */
export function FileListMenu({
  files,
  work,
  actions,
  season = null,
  tree = null,
  asks,
}: {
  files: LibraryFile_Serialize[];
  work: Work;
  actions: FileMenuActions;
  /** "Remove from list" asks first (D118). */
  asks: boolean;
  /** Opened on a season heading (D60). */
  season?: string | null;
  /** Opened on a series or season heading. */
  tree?: SeriesTreeActions | null;
}) {
  const menu = fileMenu(files, work);
  const paths = files.map((f) => f.path);
  const single = menu.single;
  return (
    <ContextMenuContent className="min-w-60">
      {tree !== null && (
        <>
          <ContextMenuItem disabled={!tree.canExpand} onSelect={tree.expand}>
            <ChevronsUpDown aria-hidden />
            Expand all
          </ContextMenuItem>
          <ContextMenuItem disabled={!tree.canCollapse} onSelect={tree.collapse}>
            <ChevronsDownUp aria-hidden />
            Collapse all
          </ContextMenuItem>
          <ContextMenuSeparator />
        </>
      )}
      {season !== null && (
        <>
          <ContextMenuItem onSelect={() => void afterMenuCloses().then(() => actions.addSubtitlesToSeason(season))}>
            <Captions aria-hidden />
            Add subtitles to episodes…
          </ContextMenuItem>
          <ContextMenuItem onSelect={() => actions.searchSeasonOnline(season)}>
            <Search aria-hidden />
            Search subtitles online for this season
          </ContextMenuItem>
          <ContextMenuSeparator />
        </>
      )}
      {single && (
        <>
          <ContextMenuItem disabled={!menu.addSubtitle} onSelect={() => actions.addSubtitle(single.path)}>
            <Captions aria-hidden />
            Add subtitle…
          </ContextMenuItem>
          <ContextMenuItem onSelect={() => actions.searchOnline(single.path)}>
            <Search aria-hidden />
            Search subtitles online
          </ContextMenuItem>
          <ContextMenuItem disabled={!menu.reveal} onSelect={() => actions.reveal(single.path)}>
            <FolderOpen aria-hidden />
            Show in folder
          </ContextMenuItem>
          <ContextMenuSeparator />
        </>
      )}
      {/* A dialog waits until the menu is gone, or Radix's page lock can stay behind. */}
      <ContextMenuItem
        disabled={!menu.originalLanguage}
        onSelect={() => void afterMenuCloses().then(() => actions.originalLanguage(paths))}
      >
        <Globe aria-hidden />
        Original language…{countSuffix(menu.count)}
      </ContextMenuItem>
      <ContextMenuItem disabled={menu.revert.length === 0} onSelect={() => actions.revert(menu.revert)}>
        <RotateCcw aria-hidden />
        Revert all changes{countSuffix(menu.revert.length)}
      </ContextMenuItem>
      <ContextMenuSeparator />
      <ContextMenuItem disabled={menu.remux.length === 0} onSelect={() => actions.remux(menu.remux)}>
        <Shuffle aria-hidden />
        Remux{countSuffix(menu.remux.length)}
      </ContextMenuItem>
      <ContextMenuItem
        disabled={menu.quickEdit.length === 0}
        title={menu.quickEditWhy ?? "Write the changed names, languages and flags into the original files (no remux)"}
        onSelect={() => void afterMenuCloses().then(() => actions.quickEdit(menu.quickEdit))}
      >
        <FilePen aria-hidden />
        Edit in place{countSuffix(menu.quickEdit.length)}
        {menu.quickEditWhy && <span className="sr-only">: {menu.quickEditWhy}</span>}
      </ContextMenuItem>
      <ContextMenuItem disabled={menu.reanalyze.length === 0} onSelect={() => actions.reanalyze(menu.reanalyze)}>
        <RefreshCw aria-hidden />
        Re-analyse{countSuffix(menu.reanalyze.length)}
      </ContextMenuItem>
      <ContextMenuSeparator />
      <ContextMenuItem
        className="text-destructive focus:text-destructive"
        onSelect={() => void afterMenuCloses().then(() => actions.remove(paths))}
      >
        <Trash2 aria-hidden />
        Remove from list{asks ? "…" : ""}{countSuffix(menu.count)}
      </ContextMenuItem>
    </ContextMenuContent>
  );
}

/**
 * Asks before "Edit in place" from the menu writes into the original files (D28), as the old app
 * did: it changes the files themselves and Revert cannot undo it.
 */
export function QuickEditDialog({
  files,
  onConfirm,
  onCancel,
}: {
  files: LibraryFile_Serialize[];
  onConfirm: () => void;
  onCancel: () => void;
}) {
  const n = files.length;
  const shown = files.slice(0, MAX_NAMES);
  return (
    <Dialog open onOpenChange={(open) => !open && onCancel()}>
      <DialogContent className="w-[30rem] gap-3 px-5 pt-4 pb-4">
        {/* Clear of the close button in the corner. */}
        <div className="flex flex-col gap-2 pr-8">
          <DialogTitle>{n === 1 ? "Edit in place?" : `Edit ${n} files in place?`}</DialogTitle>
          <DialogDescription>
            Writes the changed names, languages and flags directly into the original{" "}
            {n === 1 ? "file" : "files"} – no remux, no new file. Revert cannot undo it.
          </DialogDescription>
        </div>
        <ul className="flex flex-col gap-0.5 text-xs">
          {shown.map((f) => (
            <li key={f.path} className="truncate" title={f.path}>
              {f.name}
            </li>
          ))}
          {n > shown.length && <li className="text-muted-foreground">and {n - shown.length} more</li>}
        </ul>
        <div className="mt-1 flex justify-end gap-2">
          <Button size="sm" variant="outline" autoFocus onClick={onCancel}>
            Cancel
          </Button>
          <Button size="sm" onClick={onConfirm}>
            {n === 1 ? "Write to file" : `Write to ${n} files`}
          </Button>
        </div>
      </DialogContent>
    </Dialog>
  );
}

/**
 * Asks before files leave the list (D118), from the context menu while Settings › Appearance ›
 * Ask before removing is on: their changes and added subtitles go, the files on disk stay.
 */
export function RemoveFilesDialog({
  files,
  onConfirm,
  onCancel,
}: {
  files: LibraryFile_Serialize[];
  onConfirm: () => void;
  onCancel: () => void;
}) {
  const question = removeFilesQuestion(files.map((f) => f.name));
  return (
    <Dialog open onOpenChange={(open) => !open && onCancel()}>
      <DialogContent className="w-[30rem] gap-3 px-5 pt-4 pb-4">
        <div className="flex flex-col gap-2 pr-8">
          <DialogTitle>{question.title}</DialogTitle>
          <DialogDescription>{question.description}</DialogDescription>
        </div>
        {files.length > 1 && <NameList names={files.map((f) => ({ key: f.path, name: f.name }))} />}
        <div className="mt-1 flex justify-end gap-2">
          <Button size="sm" variant="outline" autoFocus onClick={onCancel}>
            Cancel
          </Button>
          <Button size="sm" variant="destructive" onClick={onConfirm}>
            {files.length === 1 ? "Remove" : `Remove ${files.length}`}
          </Button>
        </div>
      </DialogContent>
    </Dialog>
  );
}
