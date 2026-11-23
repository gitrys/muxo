import { useEffect, useMemo, useRef, useState, type KeyboardEvent, type ReactNode } from "react";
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
  Loader2,
  PanelLeftClose,
  Pencil,
  RefreshCw,
  SearchX,
  Unplug,
  X,
} from "lucide-react";
import type { EntryKind } from "@/bindings";
import type { DragItem, DragKind } from "@/lib/app-drag";
import { Button } from "@/components/ui/button";
import { CopyButton } from "@/components/copy-button";
import {
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuContent,
  DropdownMenuLabel,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import type { FolderSidebarState } from "@/hooks/use-folder-sidebar";
import { FILTERABLE_KINDS, TYPE_AHEAD_MS, breadcrumb, typeAheadIndex, visibleEntries } from "@/lib/folder-sidebar";
import { EMPTY_SELECTION, nextSelection, pruneSelection, type Modifiers } from "@/lib/selection";
import { cn } from "@/lib/utils";
import { FavoriteList } from "./favorite-list";
import { FolderEntryRow } from "./folder-entry-row";
import { ResizeHandle } from "./resize-handle";

// Taken over from MKV Track Worker (folder-sidebar/folder-sidebar.tsx), part 1 of D37: favorites,
// browsing, filter and order. Dragging, the context menu and the Recycle Bin follow in parts 2–3.

/** Side buttons of the mouse (MouseEvent.button): back and forward through the visited folders. */
const MOUSE_BACK = 3;
const MOUSE_FORWARD = 4;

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

type FolderSidebarProps = {
  state: FolderSidebarState;
  /** Hidden but kept (Settings tab), so it stays where it was. */
  hidden?: boolean;
};

export function FolderSidebar({ state, hidden = false }: FolderSidebarProps) {
  const { sidebar, listing, place, activeFavorite } = state;
  const [editing, setEditing] = useState(false);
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

  // A drag carries the whole selection when it starts on a selected row, else just its row (D43).
  const dragItemsFor = (path: string): DragItem[] => {
    const paths = selection.ids.size > 1 && selection.ids.has(path) ? selection.ids : new Set([path]);
    return entries
      .filter((e) => paths.has(e.path) && (e.kind === "directory" || e.kind === "video" || e.kind === "subtitle"))
      .map((e) => ({ path: e.path, name: e.name, kind: e.kind as DragKind }));
  };
  const selectedCount = selection.ids.size > 0 ? selection.ids.size : cursor !== null ? 1 : 0;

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
    else if (e.key === "Enter" && entry) state.openEntry(entry);
    else if (e.key === "Backspace") state.goUp();
    else if (e.key === "Escape") setSelection(EMPTY_SELECTION);
    else if (e.key.length === 1 && e.key !== " " && !mods.ctrl && !e.altKey) {
      // Typing jumps to the name (idea 5 of D37); letters within a second add up.
      const now = performance.now();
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
      <div
        role="listbox"
        tabIndex={0}
        aria-label={`Files in ${crumbText}`}
        aria-multiselectable="true"
        aria-activedescendant={cursor !== null ? `folder-entry-${order.indexOf(cursor)}` : undefined}
        onKeyDown={onListKeyDown}
        className="flex flex-col gap-px p-1 focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset"
      >
        {entries.map((entry, index) => (
          <div
            key={entry.path}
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
              onOpen={() => state.openEntry(entry)}
              getDragItems={() => dragItemsFor(entry.path)}
            />
          </div>
        ))}
      </div>
    );
  }

  return (
    <aside
      aria-label="Folders"
      style={{ width }}
      className={cn("relative flex min-h-0 shrink-0 flex-col border-r bg-card", hidden && "hidden")}
      onMouseDown={(e) => {
        if (e.button === MOUSE_BACK || e.button === MOUSE_FORWARD) e.preventDefault();
      }}
      onMouseUp={(e) => {
        if (e.button === MOUSE_BACK) state.goBack();
        else if (e.button === MOUSE_FORWARD) state.goForward();
      }}
    >
      <ResizeHandle
        width={width}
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
        <Button
          variant="ghost"
          size="icon-sm"
          className="size-7 shrink-0"
          onClick={() => void state.addFavorite()}
          aria-label="Add favorite folder"
          title="Add favorite folder"
        >
          <FolderPlus />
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
        <div className="flex items-center gap-1 border-t px-3 py-1.5">
          <span className="flex-1 truncate text-2xs text-muted-foreground tabular-nums">
            {listing?.truncated
              ? `Only the first ${listing.entries.length} entries`
              : listing
                ? `${entries.length} ${entries.length === 1 ? "entry" : "entries"}${isFiltered || state.filter ? " · filtered" : ""}`
                : ""}
            {selectedCount > 1 ? ` · ${selectedCount} selected` : ""}
          </span>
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
