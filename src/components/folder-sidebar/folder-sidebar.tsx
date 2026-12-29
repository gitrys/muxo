import {
  useEffect,
  useMemo,
  useRef,
  useState,
  type KeyboardEvent,
  type MouseEvent as ReactMouseEvent,
  type ReactNode,
} from "react";
import {
  ArrowDownAZ,
  ArrowUp,
  Check,
  CircleAlert,
  ClockArrowDown,
  ExternalLink,
  Filter,
  FilterX,
  FolderPlus,
  ListPlus,
  Loader2,
  PanelLeftClose,
  Pencil,
  RefreshCw,
  SearchX,
  Unplug,
  X,
} from "lucide-react";
import type { EntryKind, FolderEntry } from "@/bindings";
import type { DragItem, DragKind } from "@/lib/app-drag";
import { Button } from "@/components/ui/button";
import { CopyButton } from "@/components/copy-button";
import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuSeparator,
  ContextMenuShortcut,
  ContextMenuSub,
  ContextMenuSubContent,
  ContextMenuSubTrigger,
  ContextMenuTrigger,
} from "@/components/ui/context-menu";
import {
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuContent,
  DropdownMenuLabel,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import type { FolderSidebarState } from "@/hooks/use-folder-sidebar";
import { useSubtitleSuggestions } from "@/hooks/use-subtitle-suggestions";
import {
  DEFAULT_WIDTH,
  FILTERABLE_KINDS,
  MAX_WIDTH,
  MIN_WIDTH,
  TYPE_AHEAD_MS,
  breadcrumb,
  keepsEditing,
  typeAheadIndex,
  visibleEntries,
} from "@/lib/folder-sidebar";
import { MOUSE_BACK, MOUSE_FORWARD } from "@/lib/mouse";
import { OWN_MOUSE_HISTORY } from "@/hooks/use-mouse-history";
import { EMPTY_SELECTION, keyboardTargets, nextSelection, pointerTargets, pruneSelection, type Modifiers } from "@/lib/selection";
import { openFileProblem, orderedTargets, type SubtitleTarget } from "@/lib/sidebar-subtitles";
import { entryStatus, type SidebarStatus } from "@/lib/sidebar-status";
import { showToast } from "@/lib/toasts";
import { cn } from "@/lib/utils";
import { FavoriteList } from "./favorite-list";
import { FolderEntryRow } from "./folder-entry-row";
import { ResizeHandle } from "@/components/ui/resize-handle";

// Taken over from MKV Track Worker (folder-sidebar/folder-sidebar.tsx): favorites, browsing,
// filter and order (D37), dragging into the app (D43), the context menu and adding without
// dragging (D44). The Recycle Bin follows in part 3.

const KIND_OPTIONS: Array<{ kind: EntryKind; label: string }> = [
  { kind: "video", label: "Videos" },
  { kind: "subtitle", label: "Subtitles" },
  { kind: "archive", label: "Archives" },
  { kind: "other", label: "Other files" },
];

function StateMessage({ icon, title, children }: { icon: ReactNode; title: string; children?: ReactNode }) {
  return (
    <div className="flex flex-col items-center gap-2 px-4 py-8 text-center">
      {icon}
      <p className="text-sm font-medium text-foreground">{title}</p>
      {children}
    </div>
  );
}

/** What the sidebar can do with the file list without dragging (D44). */
export type SidebarTargets = {
  /** The listed files, for "Add to file ▸" and the suggestions. */
  files: SubtitleTarget[];
  /** The file shown in the details; null with none or several selected. */
  openFile: string | null;
  /** Videos and folders into the list, as "Add files" and "Add folder" do. */
  addToList: (paths: string[]) => void;
  addSubtitles: (file: string, subtitles: string[]) => void;
  /** What the list and the jobs say about videos and subtitles (D55). */
  status: SidebarStatus;
};

type FolderSidebarProps = {
  state: FolderSidebarState;
  targets: SidebarTargets;
  /** Hidden but kept (Settings tab), so it stays where it was. */
  hidden?: boolean;
};

export function FolderSidebar({ state, targets, hidden = false }: FolderSidebarProps) {
  const { sidebar, listing, place, activeFavorite } = state;
  const [editing, setEditing] = useState(false);
  // Removing the last favorite ends editing, so the empty state with "Add folder" shows again.
  if (editing !== keepsEditing(editing, state.favorites.length)) setEditing(false);
  // The width while the edge is dragged; null: the saved one.
  const [previewWidth, setPreviewWidth] = useState<number | null>(null);
  const [current, setCurrent] = useState<string | null>(null);
  const [rawSelection, setSelection] = useState(EMPTY_SELECTION);
  const typed = useRef({ text: "", at: 0 });
  const rows = useRef(new Map<string, HTMLDivElement>());

  const entries = useMemo(
    () => visibleEntries(listing?.entries ?? [], sidebar.visibleKinds, state.filter, sidebar.sort),
    [listing, sidebar.visibleKinds, sidebar.sort, state.filter],
  );
  const order = useMemo(() => entries.map((e) => e.path), [entries]);
  const existing = useMemo(() => new Set(order), [order]);
  // Rows that left the folder leave the selection and the cursor (derived, no extra update).
  const selection = pruneSelection(rawSelection, existing);
  const cursor = current !== null && existing.has(current) ? current : null;
  const isFiltered = sidebar.visibleKinds.length < FILTERABLE_KINDS.length;
  const width = previewWidth ?? sidebar.width;

  // A new folder starts without selection; the keyboard starts at the top.
  const shownFolder = listing ? `${listing.favoriteId}:${listing.relPath}` : null;
  const [selectionFolder, setSelectionFolder] = useState(shownFolder);
  if (selectionFolder !== shownFolder) {
    setSelectionFolder(shownFolder);
    setSelection(EMPTY_SELECTION);
    setCurrent(null);
  }

  useEffect(() => {
    if (cursor !== null) rows.current.get(cursor)?.scrollIntoView({ block: "nearest" });
  }, [cursor]);

  const isSelected = (path: string) => (selection.ids.size > 0 ? selection.ids.has(path) : path === cursor);

  const entriesOf = (paths: string[]): FolderEntry[] => {
    const wanted = new Set(paths);
    return entries.filter((e) => wanted.has(e.path));
  };
  // A drag or the menu takes the whole selection when its row is part of it, else just its row
  // (D43, D44); a key takes the selection, else the keyboard row. Both in list order.
  const entriesFor = (path: string) => entriesOf(pointerTargets(selection, path));
  const entriesForKey = (path: string) => entriesOf(keyboardTargets(selection, path, order));
  // Inside an archive only subtitles go anywhere: they are read out of it when added (D59).
  const inArchive = listing?.inArchive === true;
  const dragItemsFor = (path: string): DragItem[] =>
    entriesFor(path)
      .filter((e) => (inArchive ? e.kind === "subtitle" : e.kind === "directory" || e.kind === "video" || e.kind === "subtitle"))
      .map((e) => ({ path: e.path, name: e.name, kind: e.kind as DragKind }));
  const selectedCount = selection.ids.size > 0 ? selection.ids.size : cursor !== null ? 1 : 0;

  // Which listed file each subtitle here surely belongs to (D44).
  const suggestions = useSubtitleSuggestions(
    (listing?.entries ?? []).filter((e) => e.kind === "subtitle"),
    targets.files,
  );

  const addToList = (items: FolderEntry[]) => {
    if (items.length > 0) targets.addToList(items.map((e) => e.path));
  };
  // Alt+Enter and the menu: subtitles to the file shown in the details, as the old app did.
  const giveToOpenFile = (subtitles: FolderEntry[]) => {
    if (subtitles.length === 0) return;
    const problem = openFileProblem(targets.openFile, targets.files);
    if (problem !== null) showToast(problem, "warning");
    else if (targets.openFile !== null) targets.addSubtitles(targets.openFile, subtitles.map((e) => e.path));
  };
  // Enter and double-click: a folder opens, a video goes into the list with the selected videos.
  const openOrAdd = (entry: FolderEntry, chosen: FolderEntry[]) => {
    if (entry.opens) state.openEntry(entry);
    else if (entry.kind === "video" && !inArchive) addToList(chosen.filter((e) => e.kind === "video"));
  };
  const copyPaths = async (paths: string[]) => {
    try {
      await navigator.clipboard.writeText(paths.join("\n"));
      showToast(paths.length === 1 ? "Path copied." : `${paths.length} paths copied.`);
    } catch {
      showToast("The path could not be copied: the clipboard refused it.", "warning");
    }
  };

  // The row the context menu is for: the one right-clicked, or the keyboard row for the menu key.
  const [menuPath, setMenuPath] = useState<string | null>(null);
  const onContextMenu = (e: ReactMouseEvent) => {
    const row = (e.target as Element).closest<HTMLElement>("[data-path]");
    const path = row?.dataset.path ?? cursor;
    if (path == null || !existing.has(path)) {
      // No menu without a row; preventDefault also keeps Radix from opening it.
      e.preventDefault();
      return;
    }
    // Right-click on a row outside the selection selects just that row, as in Explorer.
    if (!isSelected(path)) choose(path, { ctrl: false, shift: false });
    else setCurrent(path);
    setMenuPath(path);
  };
  // A row that left the folder while the menu was open gets no actions.
  const menuEntries = menuPath !== null && existing.has(menuPath) ? entriesFor(menuPath) : [];
  const menuSubtitles = menuEntries.filter((e) => e.kind === "subtitle");
  const menuForList = inArchive ? [] : menuEntries.filter((e) => e.kind === "video" || e.kind === "directory");
  const openTarget = targets.files.find((f) => f.path === targets.openFile);
  const menuSuggested = menuSubtitles.length > 0 ? suggestions.get(menuSubtitles[0].path) : undefined;

  const choose = (path: string, mods: Modifiers) => {
    setSelection((prev) => nextSelection(pruneSelection(prev, existing), cursor, path, mods, order));
    setCurrent(path);
  };

  const moveTo = (index: number, mods: Modifiers) => {
    if (order.length === 0) return;
    choose(order[Math.max(0, Math.min(order.length - 1, index))], mods);
  };

  const onListKeyDown = (e: KeyboardEvent) => {
    const index = cursor === null ? -1 : order.indexOf(cursor);
    const mods = { ctrl: e.ctrlKey || e.metaKey, shift: e.shiftKey };
    const entry = cursor === null ? undefined : entries[index];
    if (e.key === "ArrowDown") moveTo(index + 1, { ctrl: false, shift: mods.shift });
    else if (e.key === "ArrowUp") moveTo(index < 0 ? 0 : index - 1, { ctrl: false, shift: mods.shift });
    else if (e.key === "Home") moveTo(0, { ctrl: false, shift: mods.shift });
    else if (e.key === "End") moveTo(order.length - 1, { ctrl: false, shift: mods.shift });
    else if ((e.key === "a" || e.key === "A") && mods.ctrl) setSelection({ ids: new Set(order), anchor: cursor });
    else if (e.key === "Enter" && e.altKey && entry)
      giveToOpenFile(entriesForKey(entry.path).filter((item) => item.kind === "subtitle"));
    else if (e.key === "Enter" && entry) openOrAdd(entry, entriesForKey(entry.path));
    else if (e.key === "Backspace") state.goUp();
    // As in the old app (D58): the selection, or the keyboard row, to the Recycle Bin.
    else if (e.key === "Delete" && entry) void state.trash(entriesForKey(entry.path));
    else if (e.key === "Escape") setSelection(EMPTY_SELECTION);
    else if (e.key.length === 1 && e.key !== " " && !mods.ctrl && !e.altKey) {
      // Typing jumps to the name (idea 5 of D37); letters within a second add up. The time is the
      // event's own, not read during render.
      const now = e.timeStamp;
      const text = now - typed.current.at < TYPE_AHEAD_MS ? typed.current.text + e.key : e.key;
      typed.current = { text, at: now };
      const found = typeAheadIndex(
        entries.map((item) => item.name),
        text,
        index,
      );
      if (found >= 0) moveTo(found, { ctrl: false, shift: false });
    } else return;
    e.preventDefault();
  };

  const crumbs = activeFavorite && place ? breadcrumb(activeFavorite.label, place.relPath) : [];
  const crumbText = crumbs.map((c) => c.label).join(" › ");
  const offline = activeFavorite !== null && state.unreachable.has(activeFavorite.id);

  let body: ReactNode;
  if (!state.ready) {
    body = null;
  } else if (state.favorites.length === 0) {
    body = (
      <StateMessage icon={<FolderPlus className="h-6 w-6 text-muted-foreground" aria-hidden />} title="No favorite folders yet">
        <p className="text-xs text-muted-foreground">Add the folders you use most, e.g. downloads or subtitles.</p>
        <Button size="sm" variant="outline" onClick={() => void state.addFavorite()}>
          Add folder
        </Button>
      </StateMessage>
    );
  } else if (state.listError !== null && !state.loading) {
    body = (
      <StateMessage
        icon={<Unplug className="h-6 w-6 text-destructive" aria-hidden />}
        title={offline ? "Folder not reachable" : "Folder can't be shown"}
      >
        <p className="text-xs break-all text-muted-foreground select-text">{state.listError}</p>
        <div className="flex items-center gap-1">
          <Button size="sm" variant="outline" onClick={state.refresh}>
            <RefreshCw aria-hidden />
            Try again
          </Button>
          <CopyButton text={state.listError} />
        </div>
      </StateMessage>
    );
  } else if (listing === null) {
    // Waiting for the folder; the rest of the window goes on meanwhile.
    body = state.loading ? (
      <p className="flex items-center justify-center gap-2 px-4 py-8 text-xs text-muted-foreground" role="status">
        <Loader2 className="h-4 w-4 animate-spin" aria-hidden />
        Opening the folder…
      </p>
    ) : null;
  } else if (entries.length === 0) {
    const hiddenByKinds = isFiltered && listing.entries.length > 0;
    body = (
      <StateMessage
        icon={<SearchX className="h-6 w-6 text-muted-foreground" aria-hidden />}
        title={state.filter ? "No matching files" : hiddenByKinds ? "Nothing matches the file types shown" : "Folder is empty"}
      >
        {state.filter ? (
          <Button size="sm" variant="ghost" onClick={() => state.setFilter("")}>
            Clear filter
          </Button>
        ) : hiddenByKinds ? (
          <Button size="sm" variant="ghost" onClick={state.showAllKinds}>
            Show all files
          </Button>
        ) : null}
      </StateMessage>
    );
  } else {
    body = (
      <ContextMenu onOpenChange={(open) => !open && setMenuPath(null)}>
        <ContextMenuTrigger asChild>
          <div
            role="listbox"
            tabIndex={0}
            aria-label={`Files in ${crumbText}`}
            aria-multiselectable="true"
            aria-activedescendant={cursor !== null ? `folder-entry-${order.indexOf(cursor)}` : undefined}
            onKeyDown={onListKeyDown}
            onContextMenu={onContextMenu}
            // A size container: the rows leave out their chips when the list is narrow (`CHIPS_FIT`).
            className="@container flex flex-col gap-px p-1 focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset"
          >
            {entries.map((entry, index) => (
              <div
                key={entry.path}
                data-path={entry.path}
                ref={(el) => {
                  if (el) rows.current.set(entry.path, el);
                  else rows.current.delete(entry.path);
                }}
              >
                <FolderEntryRow
                  entry={entry}
                  optionId={`folder-entry-${index}`}
                  current={entry.path === cursor}
                  selected={isSelected(entry.path)}
                  onSelect={(mods) => choose(entry.path, mods)}
                  onOpen={() => openOrAdd(entry, entriesFor(entry.path))}
                  getDragItems={() => dragItemsFor(entry.path)}
                  inArchive={inArchive}
                  fitsOpenFile={targets.openFile !== null && suggestions.get(entry.path) === targets.openFile}
                  status={entryStatus(targets.status, entry)}
                />
              </div>
            ))}
          </div>
        </ContextMenuTrigger>
        <ContextMenuContent className="min-w-56">
          {menuSubtitles.length > 0 && (
            <>
              <ContextMenuItem
                disabled={openTarget === undefined || openTarget.locked}
                onSelect={() => giveToOpenFile(menuSubtitles)}
                title={openFileProblem(targets.openFile, targets.files) ?? undefined}
              >
                <span className="min-w-0 truncate">
                  {openTarget ? `Add to ${openTarget.name}` : "Add to the open file"}
                </span>
                <ContextMenuShortcut>Alt+Enter</ContextMenuShortcut>
              </ContextMenuItem>
              <ContextMenuSub>
                <ContextMenuSubTrigger disabled={targets.files.length === 0}>
                  {menuSubtitles.length === 1 ? "Add to file" : `Add ${menuSubtitles.length} subtitles to file`}
                </ContextMenuSubTrigger>
                <ContextMenuSubContent className="max-h-80 max-w-[22rem]">
                  {orderedTargets(targets.files, menuSuggested).map((file) => (
                    <ContextMenuItem
                      key={file.path}
                      disabled={file.locked}
                      title={file.locked ? "Waits for or is in a remux, Quick-Edit or audio merge" : file.path}
                      onSelect={() =>
                        targets.addSubtitles(
                          file.path,
                          menuSubtitles.map((e) => e.path),
                        )
                      }
                    >
                      <span className="min-w-0 truncate">{file.name}</span>
                      {file.path === menuSuggested && (
                        <span className="ml-auto shrink-0 rounded-sm border border-primary/50 px-1 text-2xs text-primary">
                          Suggested
                        </span>
                      )}
                    </ContextMenuItem>
                  ))}
                </ContextMenuSubContent>
              </ContextMenuSub>
              {targets.files.length === 0 && (
                <p className="px-2 pb-1 text-2xs text-muted-foreground">Add a video to the list first.</p>
              )}
            </>
          )}
          {menuForList.length > 0 && (
            <ContextMenuItem onSelect={() => addToList(menuForList)}>
              {menuForList.length === 1 ? "Add to list" : `Add ${menuForList.length} to list`}
            </ContextMenuItem>
          )}
          {(menuSubtitles.length > 0 || menuForList.length > 0) && <ContextMenuSeparator />}
          <ContextMenuItem
            disabled={menuEntries.length !== 1}
            onSelect={() => menuEntries[0] && state.revealEntry(menuEntries[0])}
          >
            Show in folder
          </ContextMenuItem>
          <ContextMenuItem
            disabled={menuEntries.length === 0}
            onSelect={() => void copyPaths(menuEntries.map((e) => e.path))}
          >
            {menuEntries.length > 1 ? "Copy paths" : "Copy path"}
          </ContextMenuItem>
          <ContextMenuSeparator />
          <ContextMenuItem
            disabled={menuEntries.length === 0 || !listing.canTrash}
            title={
              listing.canTrash
                ? "Restore from the Recycle Bin if needed"
                : listing.inArchive
                  ? "Entries inside archives cannot be removed"
                  : "Network folders have no Recycle Bin"
            }
            className="text-destructive focus:text-destructive"
            onSelect={() => void state.trash(menuEntries)}
          >
            {menuEntries.length > 1 ? `Move ${menuEntries.length} to Recycle Bin` : "Move to Recycle Bin"}
            <ContextMenuShortcut>Del</ContextMenuShortcut>
          </ContextMenuItem>
        </ContextMenuContent>
      </ContextMenu>
    );
  }

  return (
    <aside
      aria-label="Folders"
      style={{ width }}
      className={cn("relative flex min-h-0 shrink-0 flex-col border-r bg-card", hidden && "hidden")}
      // The side buttons go through its folders here, not through the app's links (D80).
      {...{ [OWN_MOUSE_HISTORY]: "" }}
      onMouseDown={(e) => {
        if (e.button === MOUSE_BACK || e.button === MOUSE_FORWARD) e.preventDefault();
      }}
      onMouseUp={(e) => {
        if (e.button === MOUSE_BACK) state.goBack();
        else if (e.button === MOUSE_FORWARD) state.goForward();
      }}
    >
      <ResizeHandle
        orientation="vertical"
        value={width}
        min={MIN_WIDTH}
        max={MAX_WIDTH}
        defaultValue={DEFAULT_WIDTH}
        grow={1}
        label="Resize the folder sidebar"
        keyboard
        className="absolute top-0 -right-1 bottom-0"
        onPreview={setPreviewWidth}
        onCommit={(next) => {
          setPreviewWidth(null);
          state.commitWidth(next);
        }}
      />
      {/* Left padding as in the folded rail: "Hide folders" sits exactly where "Show folders" does. The other
          buttons are 28 px and the title shortens, so nothing runs out of a narrow sidebar. */}
      <div className="flex items-center gap-1 overflow-hidden border-b py-2 pr-3 pl-1.5">
        <Button
          variant="ghost"
          size="icon-sm"
          className="shrink-0"
          onClick={() => state.setOpen(false)}
          aria-label="Hide folders"
          title="Hide folders"
        >
          <PanelLeftClose />
        </Button>
        <h2 className="min-w-0 flex-1 truncate text-sm font-semibold">Folders</h2>
        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <Button
              variant={isFiltered ? "secondary" : "ghost"}
              size="icon-sm"
              className="size-7 shrink-0"
              aria-label="Choose which file types to show"
              title={isFiltered ? "Filter on · choose what to show" : "Showing all file types · choose what to show"}
            >
              {isFiltered ? <Filter /> : <FilterX />}
            </Button>
          </DropdownMenuTrigger>
          <DropdownMenuContent align="start">
            <DropdownMenuLabel>Show</DropdownMenuLabel>
            {KIND_OPTIONS.map(({ kind, label }) => (
              <DropdownMenuCheckboxItem
                key={kind}
                checked={sidebar.visibleKinds.includes(kind)}
                onCheckedChange={() => state.toggleKind(kind)}
                // The menu stays open to switch several kinds.
                onSelect={(e) => e.preventDefault()}
              >
                {label}
              </DropdownMenuCheckboxItem>
            ))}
          </DropdownMenuContent>
        </DropdownMenu>
        <Button
          variant={sidebar.sort === "newest" ? "secondary" : "ghost"}
          size="icon-sm"
          className="size-7 shrink-0"
          onClick={state.toggleSort}
          aria-pressed={sidebar.sort === "newest"}
          aria-label="Newest first"
          title={sidebar.sort === "newest" ? "Sorted newest first · sort by name" : "Sort newest first"}
        >
          {sidebar.sort === "newest" ? <ClockArrowDown /> : <ArrowDownAZ />}
        </Button>
        {state.favorites.length > 0 && (
          <Button
            variant={editing ? "secondary" : "ghost"}
            size="icon-sm"
            className="size-7 shrink-0"
            onClick={() => setEditing((on) => !on)}
            aria-pressed={editing}
            aria-label={editing ? "Done editing favorites" : "Edit favorites"}
            title={editing ? "Done" : "Rename, reorder or remove favorites"}
          >
            {editing ? <Check /> : <Pencil />}
          </Button>
        )}
      </div>

      {state.error && (
        <div role="alert" className="flex items-start gap-1.5 border-b bg-destructive/10 px-3 py-2 text-xs">
          <CircleAlert className="mt-0.5 h-3.5 w-3.5 shrink-0 text-destructive" aria-hidden />
          <span className="min-w-0 flex-1 select-text">{state.error}</span>
          <Button variant="ghost" size="icon-sm" className="h-5 w-5" onClick={state.dismissError} aria-label="Dismiss">
            <X className="h-3 w-3" />
          </Button>
        </div>
      )}

      {state.favorites.length > 0 && (
        <FavoriteList
          favorites={state.favorites}
          activeId={activeFavorite?.id ?? null}
          unreachable={state.unreachable}
          editing={editing}
          onSelect={state.selectFavorite}
          onRename={state.renameFavorite}
          onMove={state.moveFavorite}
          onRemove={(id) => void state.removeFavorite(id)}
          onAdd={() => void state.addFavorite()}
        />
      )}

      {activeFavorite && place && !editing && (
        <div className="flex flex-col gap-1.5 border-t px-2 py-2">
          <div className="flex min-w-0 items-center gap-1">
            <Button
              variant="ghost"
              size="icon-sm"
              className="h-6 w-6 shrink-0"
              disabled={crumbs.length <= 1}
              onClick={state.goUp}
              aria-label="Up one folder"
              title="Up one folder (Backspace)"
            >
              <ArrowUp className="h-3.5 w-3.5" />
            </Button>
            <nav aria-label="Folder path" className="flex min-w-0 items-center gap-1 font-mono text-2xs text-muted-foreground" title={crumbText}>
              {crumbs.map((crumb, index) => {
                const last = index === crumbs.length - 1;
                return (
                  <span key={`${index}-${crumb.relPath}`} className={cn("flex items-center gap-1", last ? "min-w-0 flex-1" : "shrink-0")}>
                    {index > 0 && <span className="text-muted-foreground/60">›</span>}
                    {last ? (
                      <span className="truncate" aria-current="location">
                        {crumb.label}
                      </span>
                    ) : (
                      <button
                        type="button"
                        className="truncate hover:text-foreground hover:underline focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring"
                        onClick={() => state.navigateTo(crumb.relPath)}
                      >
                        {crumb.label}
                      </button>
                    )}
                  </span>
                );
              })}
            </nav>
          </div>
          <input
            type="search"
            value={state.filter}
            onChange={(e) => state.setFilter(e.target.value)}
            placeholder="Filter"
            aria-label="Filter files by name"
            className="h-7 w-full rounded-md border bg-background px-2 text-xs placeholder:text-muted-foreground focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring"
          />
        </div>
      )}

      {/* A click on empty space clears the selection, like in Explorer. */}
      <div
        onClick={(e) => {
          if (!(e.target as Element).closest('[role="option"], button, input')) setSelection(EMPTY_SELECTION);
        }}
        className="relative min-h-0 flex-1 overflow-y-auto [scrollbar-gutter:stable]"
      >
        {state.loading && listing !== null && (
          <div className="absolute top-2 right-2" role="status">
            <Loader2 className="h-4 w-4 animate-spin text-muted-foreground" aria-label="Loading" />
          </div>
        )}
        {!editing && body}
      </div>

      {activeFavorite && place && !editing && (
        <div className="flex h-11 shrink-0 items-center gap-1 border-t px-3">
          <span
            className="flex-1 truncate text-2xs text-muted-foreground tabular-nums"
            title={
              listing === null
                ? undefined
                : listing.inArchive
                  ? "A ZIP archive: browse it and add its subtitles to files; nothing in it can be changed"
                  : listing.watching
                    ? "Updates by itself when files change here"
                    : "Changes here are not picked up automatically · use Refresh"
            }
          >
            {listing?.truncated
              ? `Only the first ${listing.entries.length} entries`
              : listing
                ? `${entries.length} ${entries.length === 1 ? "entry" : "entries"}${isFiltered || state.filter ? " · filtered" : ""}`
                : ""}
            {selectedCount > 1 ? ` · ${selectedCount} selected` : ""}
            {listing === null ? "" : listing.inArchive ? " · in archive, read only" : listing.watching ? "" : " · manual refresh"}
          </span>
          <Button
            variant="ghost"
            size="icon-sm"
            className="h-6 w-6"
            disabled={listing === null || listing.inArchive}
            onClick={() => listing && targets.addToList([listing.path])}
            aria-label="Add this folder"
            title="Add this folder to the list, with its subfolders"
          >
            <ListPlus className="h-3.5 w-3.5" />
          </Button>
          <Button variant="ghost" size="icon-sm" className="h-6 w-6" onClick={state.refresh} aria-label="Refresh" title="Refresh">
            <RefreshCw className="h-3.5 w-3.5" />
          </Button>
          <Button
            variant="ghost"
            size="icon-sm"
            className="h-6 w-6"
            onClick={state.openInFileManager}
            aria-label="Show in folder"
            title="Open this folder in the file manager"
          >
            <ExternalLink className="h-3.5 w-3.5" />
          </Button>
        </div>
      )}
    </aside>
  );
}
