import {
  Captions,
  CircleCheck,
  ChevronsDownUp,
  ChevronsUpDown,
  FilePen,
  FolderOpen,
  Ellipsis,
  Globe,
  RefreshCw,
  RotateCcw,
  Search,
  Shuffle,
  Trash2,
} from "lucide-react";
import type { LibraryFile_Serialize } from "@/bindings";
import { collapseSeasons, expandSeries, seriesOf, type FileGroups } from "@/lib/file-groups";
import type { Work } from "@/lib/work";
import { Button } from "@/components/ui/button";
import { ContextMenuContent } from "@/components/ui/context-menu";
import { DropdownMenu, DropdownMenuContent, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import { ContextMenuEntries, DropdownMenuEntries, type MenuEntry } from "@/components/ui/menu-entries";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import { afterMenuCloses, countSuffix, fileMenu, removeFilesQuestion } from "@/lib/file-menu";
import { NameList } from "@/components/name-list";
import { cn } from "@/lib/utils";

/** What the right-click menu of the file list can do (D52); the app wires it to the commands. */
export type FileMenuActions = {
  remux: (paths: string[]) => void;
  /** Asks first (`QuickEditDialog`), then writes into these files. */
  quickEdit: (paths: string[]) => void;
  reanalyze: (paths: string[]) => void;
  /** Takes back the changes by hand of these files. */
  revert: (paths: string[]) => void;
  /** Removes from the list, after `RemoveFilesDialog` while Ask before removing is on (D118). */
  remove: (paths: string[]) => void;
  /** Opens the original-language dialog for these files. */
  originalLanguage: (paths: string[]) => void;
  /** Takes the uncertain TMDB matches of these files as right (D185). */
  confirmTmdb: (paths: string[]) => void;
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

export type FileMenuInput = {
  files: LibraryFile_Serialize[];
  work: Work;
  actions: FileMenuActions;
  /** "Remove from list" asks first (D118). */
  asks: boolean;
  /** Opened on a season heading (D60). */
  season?: string | null;
  /** Opened on a series or season heading. */
  tree?: SeriesTreeActions | null;
};

/**
 * "Expand all" / "Collapse all" for the series of the heading `group` (the series or one of its
 * seasons) in a grouped list; null for any other heading. `apply` takes the new collapsed set.
 */
export function seriesTreeOf(
  groups: FileGroups,
  group: string | null,
  collapsed: ReadonlySet<string>,
  apply: (next: ReadonlySet<string>) => void,
): SeriesTreeActions | null {
  const show = group === null ? undefined : seriesOf(groups, group);
  return show === undefined
    ? null
    : {
        canExpand: collapsed.has(show.id) || show.seasons.some((season) => collapsed.has(season.id)),
        canCollapse: collapsed.has(show.id) || show.seasons.some((season) => !collapsed.has(season.id)),
        expand: () => apply(expandSeries(collapsed, show)),
        collapse: () => apply(collapseSeasons(collapsed, show)),
      };
}

/** The two menu entries of `tree`, without a line after them. */
export function seriesTreeEntries(tree: SeriesTreeActions): MenuEntry[] {
  return [
    { kind: "item", key: "expand", label: "Expand all", icon: ChevronsUpDown, disabled: !tree.canExpand, onSelect: tree.expand },
    { kind: "item", key: "collapse", label: "Collapse all", icon: ChevronsDownUp, disabled: !tree.canCollapse, onSelect: tree.collapse },
  ];
}

/**
 * The entries of the file menu for `files` (D52), as in the old app (`queue-row-menu.tsx`): for
 * one file adding a subtitle and showing it in its folder, then for all of them the original
 * language, taking back the changes, remux, edit in place, re-analyse and removing from the list.
 * An entry acts on the files it can (the count says how many) and is off when none can. Written
 * once as data (D94), so the right-click and the "⋯" of a heading show the same (UI audit P10).
 */
export function fileMenuEntries({ files, work, actions, asks, season = null, tree = null }: FileMenuInput): MenuEntry[] {
  const menu = fileMenu(files, work);
  const paths = files.map((f) => f.path);
  const single = menu.single;
  // A dialog waits until the menu is gone, or Radix's page lock can stay behind.
  const afterMenu = (open: () => void) => () => void afterMenuCloses().then(open);
  const entries: MenuEntry[] = [];
  if (tree !== null) entries.push(...seriesTreeEntries(tree), { kind: "separator", key: "tree-line" });
  if (season !== null) {
    entries.push(
      {
        kind: "item",
        key: "season-subtitles",
        label: "Add subtitles to episodes…",
        icon: Captions,
        onSelect: afterMenu(() => actions.addSubtitlesToSeason(season)),
      },
      {
        kind: "item",
        key: "season-online",
        label: "Search subtitles online for this season",
        icon: Search,
        onSelect: () => actions.searchSeasonOnline(season),
      },
      { kind: "separator", key: "season-line" },
    );
  }
  if (single) {
    entries.push(
      { kind: "item", key: "subtitle", label: "Add subtitle…", icon: Captions, disabled: !menu.addSubtitle, onSelect: () => actions.addSubtitle(single.path) },
      { kind: "item", key: "online", label: "Search subtitles online", icon: Search, onSelect: () => actions.searchOnline(single.path) },
      { kind: "item", key: "reveal", label: "Show in folder", icon: FolderOpen, disabled: !menu.reveal, onSelect: () => actions.reveal(single.path) },
      { kind: "separator", key: "single-line" },
    );
  }
  entries.push(
    {
      kind: "item",
      key: "language",
      label: `Original language…${countSuffix(menu.count)}`,
      icon: Globe,
      disabled: !menu.originalLanguage,
      onSelect: afterMenu(() => actions.originalLanguage(paths)),
    },
  );
  // Only where it helps: a file with an uncertain TMDB match (D185).
  if (menu.confirmTmdb.length > 0) {
    entries.push({
      kind: "item",
      key: "confirm-tmdb",
      label: `Confirm TMDB match${countSuffix(menu.confirmTmdb.length)}`,
      icon: CircleCheck,
      onSelect: () => actions.confirmTmdb(menu.confirmTmdb),
    });
  }
  entries.push(
    {
      kind: "item",
      key: "revert",
      label: `Revert all changes${countSuffix(menu.revert.length)}`,
      icon: RotateCcw,
      disabled: menu.revert.length === 0,
      onSelect: () => actions.revert(menu.revert),
    },
    { kind: "separator", key: "edit-line" },
    {
      kind: "item",
      key: "remux",
      label: `Remux${countSuffix(menu.remux.length)}`,
      icon: Shuffle,
      disabled: menu.remux.length === 0,
      onSelect: () => actions.remux(menu.remux),
    },
    {
      kind: "item",
      key: "quick-edit",
      label: `Edit in place${countSuffix(menu.quickEdit.length)}`,
      icon: FilePen,
      blocked: menu.quickEditWhy,
      hint: "Write the changed names, languages and flags into the original files (no remux)",
      onSelect: afterMenu(() => actions.quickEdit(menu.quickEdit)),
    },
    {
      kind: "item",
      key: "reanalyse",
      label: `Re-analyse${countSuffix(menu.reanalyze.length)}`,
      icon: RefreshCw,
      disabled: menu.reanalyze.length === 0,
      onSelect: () => actions.reanalyze(menu.reanalyze),
    },
    { kind: "separator", key: "remove-line" },
    {
      kind: "item",
      key: "remove",
      label: `Remove from list${asks ? "…" : ""}${countSuffix(menu.count)}`,
      icon: Trash2,
      destructive: true,
      onSelect: afterMenu(() => actions.remove(paths)),
    },
  );
  return entries;
}

/** The file menu as a right-click menu (D52). */
export function FileListMenu(props: FileMenuInput) {
  return (
    <ContextMenuContent className="min-w-60">
      <ContextMenuEntries entries={fileMenuEntries(props)} />
    </ContextMenuContent>
  );
}

/**
 * The file menu behind a "⋯" (UI audit P10): a section heading in Main, the head of the season
 * view. `input` is read only when the menu opens, so a long list does not work out every heading's
 * entries on each render.
 */
export function FileMenuButton({ label, input, className }: { label: string; input: () => FileMenuInput; className?: string }) {
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button size="sm" variant="ghost" className={cn("h-6 w-6 shrink-0 p-0", className)} aria-label={label} title={label}>
          <Ellipsis className="size-3.5" aria-hidden />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="min-w-60">
        <LazyEntries input={input} />
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

/** Mounted only while the menu is open. */
function LazyEntries({ input }: { input: () => FileMenuInput }) {
  return <DropdownMenuEntries entries={fileMenuEntries(input())} />;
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
        <NameList names={files.map((f) => ({ key: f.path, name: f.name, title: f.path }))} />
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
