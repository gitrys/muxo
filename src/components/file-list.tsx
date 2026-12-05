import { useEffect, useMemo, useRef, useState, type KeyboardEvent, type MouseEvent } from "react";
import {
  ChevronDown,
  ChevronRight,
  CircleAlert,
  CircleCheck,
  Clock,
  FilePlus,
  FileQuestion,
  FolderPlus,
  LoaderCircle,
  Search,
  TriangleAlert,
} from "lucide-react";
import type { FileStatus_Serialize, FileWork_Serialize, LibraryFile_Serialize } from "@/bindings";
import { FileListMenu, type FileMenuActions, type SeriesTreeActions } from "@/components/file-list-menu";
import { RemuxStateLine } from "@/components/remux-status";
import { ContextMenu, ContextMenuTrigger } from "@/components/ui/context-menu";
import { useCollapsedGroups } from "@/hooks/use-collapsed-groups";
import { Button } from "@/components/ui/button";
import {
  MOVIES_SECTION,
  collapseSeasons,
  episodeCode,
  expandSeries,
  groupFiles,
  matchesQuery,
  seasonLabel,
  seriesOf,
  visibleOrder,
} from "@/lib/file-groups";
import { FILE_FILTERS, filterCounts, matchesFilter, type FileFilter } from "@/lib/file-filter";
import { listStatus, totalBytes } from "@/lib/list-status";
import { appDropZoneRef } from "@/lib/app-drag";
import { acceptsDrop, DROP_FRAME, dropPlan, type DropPlan, type DropTarget } from "@/lib/drop-plan";
import { isSeasonId } from "@/lib/season-subtitles";
import type { Work } from "@/lib/work";
import { rowMenuTargets } from "@/lib/file-menu";
import { nextSelection, targetsFor, type Modifiers, type MultiSelection } from "@/lib/selection";
import { formatSize } from "@/lib/folder-sidebar";
import { FILE_LIST_SHORTCUTS, actionOf, ariaShortcuts } from "@/lib/shortcuts";
import { cn } from "@/lib/utils";

/** How long the first Delete press waits for the second one. */
const DELETE_CONFIRM_MS = 3000;

/** The keys of a file row, for screen readers. */
const FILE_LIST_ARIA = ariaShortcuts(FILE_LIST_SHORTCUTS);

type FileListProps = {
  files: LibraryFile_Serialize[];
  /** The file the detail pane shows. */
  current: string | null;
  selection: MultiSelection;
  onChange: (current: string | null, selection: MultiSelection) => void;
  onRemove: (paths: string[]) => void;
  /** Delete asks a second press first (Settings › Appearance › Ask before removing, D118). */
  confirmRemoval: boolean;
  /** An analysis is running, so pending files are being analysed (else they wait for a retry). */
  analysing: boolean;
  /** Where the files stand with remux and Quick-Edit, from the backend (D27, D83). */
  work: Work;
  /** Done files are listed too (else hidden, Inventar 1.4). */
  showDone: boolean;
  onToggleShowDone: () => void;
  /** Takes the done files out of the list (not off the disk). */
  onClearDone: (paths: string[]) => void;
  /** The quick filter shown as chips (D41). */
  filter: FileFilter;
  onFilter: (filter: FileFilter) => void;
  onAddFiles: () => void;
  onAddFolder: () => void;
  /** A drop from the folder sidebar (D43): videos and folders into the list, subtitles to a file. */
  onDrop: (plan: DropPlan) => void;
  /** What the right-click menu does (D52). */
  menu: FileMenuActions;
  /** The series or season shown on the right instead of a file (D126). */
  selectedGroup: string | null;
  /** A click on a series or season row beside its chevron: show it on the right (D126). */
  onSelectGroup: (id: string) => void;
};

/** `dropOn` for a drop on the list as such (not on one of its files); no path looks like it. */
const LIST_DROP = "\u0000list";

/**
 * The files, grouped into movies and series (seasons, episodes), with search and multi-selection
 * as in the old app: Ctrl+click, Shift+click, Ctrl+A, Esc, arrow keys (Shift for a range). Delete
 * removes the file or the selection from the list after a second press. A right-click (or the menu
 * key) opens the context menu for the selection, the row, or all files of a show or season (D52).
 */
export function FileList({
  files,
  current,
  selection,
  onChange,
  onRemove,
  confirmRemoval,
  analysing,
  work,
  showDone,
  onToggleShowDone,
  onClearDone,
  filter,
  onFilter,
  onAddFiles,
  onAddFolder,
  onDrop,
  menu,
  selectedGroup,
  onSelectGroup,
}: FileListProps) {
  const [query, setQuery] = useState("");
  // Kept across starts (D160).
  const { collapsed, ready: collapsedRead, set: storeCollapsed } = useCollapsedGroups();
  // The file the first Delete press was on and how many files it would remove.
  const [armed, setArmed] = useState<{ path: string; count: number } | null>(null);
  const rows = useRef(new Map<string, HTMLButtonElement>());
  // Where a drop from the sidebar would land: LIST_DROP, a file path, or nothing (D43).
  const [dropOn, setDropOn] = useState<string | null>(null);
  // The files the open context menu acts on (D52); null while it is closed.
  const [menuPaths, setMenuPaths] = useState<string[] | null>(null);
  // The season heading the menu was opened on (D60): it offers adding subtitles to its episodes.
  const [menuSeason, setMenuSeason] = useState<string | null>(null);
  // The section heading the menu was opened on: on a series or season it expands or collapses the series.
  const [menuGroup, setMenuGroup] = useState<string | null>(null);

  // A drop zone for the list or one file. The frame goes where something lands: on a file only
  // when subtitles go to it; videos and folders dropped on a file go into the list, so the list
  // is framed then.
  const dropZone = (target: DropTarget) =>
    appDropZoneRef({
      accepts: (items) => acceptsDrop(dropPlan(items, target)),
      onOver: (items, isTarget) => {
        const plan = dropPlan(items, target);
        const frame = !isTarget || !acceptsDrop(plan) ? null : (plan.toSeason?.id ?? plan.subtitlesTo ?? LIST_DROP);
        if (frame !== null) setDropOn(frame);
        else if (isTarget) setDropOn(null);
      },
      onLeave: () => setDropOn(null),
      onDrop: (items) => {
        setDropOn(null);
        onDrop(dropPlan(items, target));
      },
    });
  const listZone = dropZone({ kind: "list" });

  const done = useMemo(() => files.filter((f) => work.of(f.path)?.state === "done"), [files, work]);
  // Search and hidden done files first; the chips count these, then their filter applies (D41).
  const searched = useMemo(() => {
    const hidden = showDone ? new Set<string>() : new Set(done.map((f) => f.path));
    return files.filter((f) => !hidden.has(f.path) && matchesQuery(f, query));
  }, [files, query, done, showDone]);
  const counts = useMemo(() => filterCounts(searched, work), [searched, work]);
  const shown = useMemo(
    () => searched.filter((f) => matchesFilter(f, filter, work)),
    [searched, filter, work],
  );
  const groups = useMemo(() => groupFiles(shown), [shown]);
  // The sections of all files, hidden ones too: their collapsed state is kept when saving (D160).
  const allGroups = useMemo(() => groupFiles(files), [files]);
  const setCollapsed = (change: (prev: ReadonlySet<string>) => ReadonlySet<string>) =>
    storeCollapsed(change(collapsed), allGroups);
  const searching = query.trim() !== "";
  const status = listStatus({
    total: files.length,
    shown: shown.length,
    searching,
    filtered: filter !== "all",
    selected: selection.ids.size,
    done: done.length,
    showDone,
    // The size of the files counted first: the shown ones while searching or filtering.
    bytes: totalBytes(searching || filter !== "all" ? shown : files),
  });
  const order = useMemo(() => visibleOrder(groups, collapsed), [groups, collapsed]);
  // The shown files under each section header, for a right-click on the header (D52).
  const groupPaths = useMemo(() => {
    const paths = new Map<string, string[]>([[MOVIES_SECTION, groups.movies.map((f) => f.path)]]);
    for (const show of groups.series) {
      paths.set(
        show.id,
        show.seasons.flatMap((season) => season.files.map((f) => f.path)),
      );
      for (const season of show.seasons) paths.set(season.id, season.files.map((f) => f.path));
    }
    return paths;
  }, [groups]);

  useEffect(() => {
    if (armed === null) return;
    const timer = window.setTimeout(() => setArmed(null), DELETE_CONFIRM_MS);
    return () => window.clearTimeout(timer);
  }, [armed]);

  function choose(path: string, mods: Modifiers) {
    onChange(path, nextSelection(selection, current, path, mods, order));
  }

  function toggle(section: string) {
    setCollapsed((prev) => {
      const next = new Set(prev);
      if (next.has(section)) next.delete(section);
      else next.add(section);
      return next;
    });
  }

  function onRowClick(event: MouseEvent, path: string) {
    choose(path, { ctrl: event.ctrlKey || event.metaKey, shift: event.shiftKey });
  }

  // The keys come from the shortcut list (D32), which the overview in the settings shows too.
  function onRowKeyDown(event: KeyboardEvent, path: string) {
    const action = actionOf(FILE_LIST_SHORTCUTS, event);
    switch (action) {
      case "previous":
      case "next":
      case "extendUp":
      case "extendDown": {
        const down = action === "next" || action === "extendDown";
        const next = order[order.indexOf(path) + (down ? 1 : -1)];
        event.preventDefault();
        if (next === undefined) return;
        choose(next, { ctrl: false, shift: action === "extendUp" || action === "extendDown" });
        rows.current.get(next)?.focus();
        return;
      }
      case "selectAll":
        event.preventDefault();
        onChange(current ?? path, { ids: new Set(order), anchor: current ?? path });
        return;
      case "clearSelection":
        onChange(current, { ids: new Set(), anchor: selection.anchor });
        return;
      case "remove": {
        event.preventDefault();
        const targets = targetsFor(selection, path);
        if (!confirmRemoval || armed?.path === path) {
          setArmed(null);
          onRemove(targets);
        } else {
          setArmed({ path, count: targets.length });
        }
        return;
      }
      case null:
        return;
    }
  }

  // A right-click on a row acts on the selection when the row is part of it, else on the row,
  // which becomes the selection (as in Explorer); on a section header on all its shown files.
  // The menu key does the same for the focused row. Elsewhere no menu opens.
  function onContextMenu(event: MouseEvent) {
    const target = event.target as Element;
    const path = target.closest<HTMLElement>("[data-path]")?.dataset.path;
    if (path !== undefined) {
      const { paths, select } = rowMenuTargets(selection, path);
      if (select) choose(path, { ctrl: false, shift: false });
      setMenuPaths(paths);
      setMenuSeason(null);
      setMenuGroup(null);
      return;
    }
    const group = target.closest<HTMLElement>("[data-group]")?.dataset.group;
    const paths = group === undefined ? undefined : groupPaths.get(group);
    if (paths !== undefined && paths.length > 0) {
      setMenuPaths(paths);
      setMenuSeason(group !== undefined && isSeasonId(group) ? group : null);
      setMenuGroup(group ?? null);
      return;
    }
    // No menu without files; preventDefault also keeps Radix from opening it.
    event.preventDefault();
  }
  const menuFiles = menuPaths === null ? [] : files.filter((f) => menuPaths.includes(f.path));
  const menuShow = menuGroup === null ? undefined : seriesOf(groups, menuGroup);
  const menuTree: SeriesTreeActions | null =
    menuShow === undefined
      ? null
      : {
          canExpand: collapsed.has(menuShow.id) || menuShow.seasons.some((season) => collapsed.has(season.id)),
          canCollapse: collapsed.has(menuShow.id) || menuShow.seasons.some((season) => !collapsed.has(season.id)),
          expand: () => setCollapsed((prev) => expandSeries(prev, menuShow)),
          collapse: () => setCollapsed((prev) => collapseSeasons(prev, menuShow)),
        };

  // A click on empty space in the list gives it the focus (tabIndex -1, not a Tab stop): there
  // Ctrl+A selects every file shown and Esc clears, as on a row, instead of selecting page text.
  function onListKeyDown(event: KeyboardEvent) {
    if (event.target !== event.currentTarget) return;
    const action = actionOf(FILE_LIST_SHORTCUTS, event);
    if (action === "selectAll") {
      event.preventDefault();
      const first = current ?? order[0];
      if (first !== undefined) onChange(first, { ids: new Set(order), anchor: first });
    } else if (action === "clearSelection") {
      onChange(current, { ids: new Set(), anchor: selection.anchor });
    }
  }

  // Always the same three lines (D41): adding, search, quick filters; nothing comes and goes.
  const header = (
    <div className="flex flex-col gap-1.5 border-b p-2">
      <div className="flex gap-1.5">
        <Button size="sm" variant="outline" className="min-w-0 flex-1" onClick={onAddFiles}>
          <FilePlus aria-hidden />
          Add files
        </Button>
        <Button size="sm" variant="outline" className="min-w-0 flex-1" onClick={onAddFolder}>
          <FolderPlus aria-hidden />
          Add folder
        </Button>
      </div>
      <label className="relative block">
        <span className="sr-only">Search files</span>
        <Search
          className="pointer-events-none absolute top-1/2 left-2.5 h-3.5 w-3.5 -translate-y-1/2 text-muted-foreground"
          aria-hidden
        />
        <input
          type="search"
          value={query}
          onChange={(event) => setQuery(event.target.value)}
          placeholder="Search files"
          className="h-8 w-full rounded-md border bg-background pr-2.5 pl-8 text-sm placeholder:text-muted-foreground focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring"
        />
      </label>
      {/* One line that never wraps, so a count with one more digit moves nothing below. */}
      <div role="group" aria-label="Show" className="flex flex-nowrap gap-1 overflow-hidden">
        {FILE_FILTERS.map(({ id, label, title }) => (
          <button
            key={id}
            type="button"
            aria-pressed={filter === id}
            title={title}
            onClick={() => onFilter(id)}
            className={cn(
              "inline-flex h-7 shrink-0 items-center gap-1 rounded-pill border px-2 text-xs outline-hidden focus-visible:ring-2 focus-visible:ring-ring",
              filter === id ? "border-foreground bg-foreground font-semibold text-background" : "border-border hover:bg-muted",
            )}
          >
            {id === "review" && (
              // Invisible without cases, so the chips never shift.
              <TriangleAlert
                className={cn("h-3 w-3 shrink-0 text-warning", counts.review === 0 && "opacity-0")}
                aria-hidden
              />
            )}
            {label}
            <span className="tabular-nums opacity-70">{counts[id]}</span>
          </button>
        ))}
      </div>
    </div>
  );

  if (files.length === 0) {
    return (
      <div ref={listZone} className={cn("flex h-full flex-col", dropOn === LIST_DROP && DROP_FRAME)}>
        {header}
        <p className="flex flex-col items-center gap-2 px-4 py-10 text-center text-sm text-muted-foreground">
          No files yet. Add files or a folder, or drop them onto the window.
        </p>
      </div>
    );
  }

  // One row is reachable with Tab: the current file if it is visible, else the first visible one.
  const tabStop = current !== null && order.includes(current) ? current : order[0];

  const renderRow = (file: LibraryFile_Serialize, indented: boolean) => {
    const isCurrent = file.path === current;
    const inSelection = selection.ids.has(file.path);
    const code = file.series ? episodeCode(file.series) : null;
    const rowZone = dropZone({
      kind: "file",
      path: file.path,
      locked: work.locked(file.path),
    });
    return (
      <li key={file.path}>
        <button
          type="button"
          ref={(el) => {
            rowZone(el);
            if (el) rows.current.set(file.path, el);
            else rows.current.delete(file.path);
          }}
          data-path={file.path}
          onClick={(event) => onRowClick(event, file.path)}
          // Keeps Shift+click from selecting text.
          onMouseDown={(event) => event.shiftKey && event.preventDefault()}
          onKeyDown={(event) => onRowKeyDown(event, file.path)}
          onBlur={() => setArmed((a) => (a?.path === file.path ? null : a))}
          aria-current={isCurrent ? "true" : undefined}
          aria-pressed={selection.ids.size > 0 ? inSelection : undefined}
          aria-keyshortcuts={FILE_LIST_ARIA}
          tabIndex={file.path === tabStop ? 0 : -1}
          title={file.path}
          className={cn(
            "flex w-full flex-col gap-0.5 rounded-md border border-transparent py-1.5 pr-2.5 text-left transition-colors",
            indented ? "pl-7" : "pl-2.5",
            "hover:bg-accent focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring",
            inSelection && "bg-primary/10 hover:bg-primary/15",
            isCurrent && "border-primary/50",
            dropOn === file.path && DROP_FRAME,
          )}
        >
          <span className="flex items-baseline gap-2">
            {code && <span className="shrink-0 text-xs font-semibold text-primary tabular-nums">{code}</span>}
            <span className="min-w-0 flex-1 truncate text-sm font-semibold">{file.name}</span>
            {/* Its place is kept before the analysis too, so the name does not move when it comes (D38). */}
            <span className="w-16 shrink-0 text-right text-xs text-muted-foreground tabular-nums">
              {formatSize(file.size)}
            </span>
          </span>
          {armed?.path === file.path ? (
            <span className="text-xs font-medium text-destructive" aria-live="assertive">
              Press Delete again to remove {armed.count === 1 ? "it" : `${armed.count} files`} from the list
            </span>
          ) : (
            <FileLine file={file} work={work.of(file.path)} analysing={analysing} />
          )}
        </button>
      </li>
    );
  };

  return (
    <div ref={listZone} className={cn("flex h-full flex-col", dropOn === LIST_DROP && DROP_FRAME)}>
      {header}

      <ContextMenu onOpenChange={(open) => !open && setMenuPaths(null)}>
        <ContextMenuTrigger asChild>
          <div
            className="min-h-0 flex-1 overflow-y-auto p-2 outline-hidden"
            tabIndex={-1}
            onKeyDown={onListKeyDown}
            onContextMenu={onContextMenu}
            // A click on empty space clears the multi-selection like Esc; the open file stays.
            onClick={(event) => {
              const onControl = (event.target as Element).closest("button, a, input");
              if (!onControl && selection.ids.size > 0) onChange(current, { ids: new Set(), anchor: selection.anchor });
            }}
          >
            {shown.length === 0 &&
              (filter !== "all" ? (
                <p className="flex flex-col items-center gap-2 px-2 py-6 text-center text-sm text-muted-foreground">
                  No file matches this filter{query.trim() === "" ? "" : " among the search results"}.
                  <Button size="sm" variant="outline" onClick={() => onFilter("all")}>
                    Show all files
                  </Button>
                </p>
              ) : (
                <p className="px-2 py-6 text-center text-sm text-muted-foreground">
                  {query.trim() === "" && done.length > 0 && !showDone
                    ? "All files are done and hidden."
                    : "No file matches the search."}
                </p>
              ))}

            {/* The sections wait for the saved collapsed state, so they do not open and shut. */}
            {collapsedRead && groups.movies.length > 0 && (
              <section aria-label="Movies" className="mb-2">
                <SectionHeader
                  group={MOVIES_SECTION}
                  label="Movies"
                  count={groups.movies.length}
                  expanded={!collapsed.has(MOVIES_SECTION)}
                  onToggle={() => toggle(MOVIES_SECTION)}
                />
                {!collapsed.has(MOVIES_SECTION) && (
                  <ul className="flex flex-col gap-0.5">{groups.movies.map((f) => renderRow(f, false))}</ul>
                )}
              </section>
            )}

            {(collapsedRead ? groups.series : []).map((show) => (
              <section key={show.id} aria-label={show.name} className="mb-2">
                <SectionHeader
                  group={show.id}
                  label={show.name}
                  count={show.count}
                  expanded={!collapsed.has(show.id)}
                  onToggle={() => toggle(show.id)}
                  selected={selectedGroup === show.id}
                  onSelect={() => onSelectGroup(show.id)}
                />
                {!collapsed.has(show.id) &&
                  show.seasons.map((season) => (
                    <div key={season.id} role="group" aria-label={`${show.name}, ${seasonLabel(season.season)}`}>
                      <SectionHeader
                        group={season.id}
                        label={seasonLabel(season.season)}
                        count={season.files.length}
                        expanded={!collapsed.has(season.id)}
                        onToggle={() => toggle(season.id)}
                        selected={selectedGroup === season.id}
                        onSelect={() => onSelectGroup(season.id)}
                        level={2}
                        // Subtitles dropped here go to its episodes, through a dialog (D60).
                        dropRef={dropZone({ kind: "season", id: season.id })}
                        framed={dropOn === season.id}
                      />
                      {!collapsed.has(season.id) && (
                        <ul className="flex flex-col gap-0.5">{season.files.map((f) => renderRow(f, true))}</ul>
                      )}
                    </div>
                  ))}
              </section>
            ))}
          </div>
        </ContextMenuTrigger>
        {/* A file that left the list while the menu was open gets no actions. */}
        {menuFiles.length > 0 && (
          <FileListMenu
            files={menuFiles}
            work={work}
            actions={menu}
            season={menuSeason}
            tree={menuTree}
            asks={confirmRemoval}
          />
        )}
      </ContextMenu>

      {/* Always there with the same height, so nothing in the list moves when it changes (D38). */}
      <div className="flex h-11 shrink-0 items-center gap-1 border-t px-3 text-xs text-muted-foreground">
        <span className="min-w-0 flex-1 truncate tabular-nums" aria-live="polite" title={status}>
          {status}
        </span>
        {done.length > 0 && (
          <>
            <Button
              size="sm"
              variant="ghost"
              className="h-7 shrink-0 px-2 text-xs"
              aria-pressed={showDone}
              onClick={onToggleShowDone}
            >
              {showDone ? "Hide done" : "Show done"}
            </Button>
            <Button
              size="sm"
              variant="ghost"
              className="h-7 shrink-0 px-2 text-xs"
              title="Takes the done files out of the list; the files on disk stay"
              onClick={() => onClearDone(done.map((f) => f.path))}
            >
              Clear done
            </Button>
          </>
        )}
      </div>
    </div>
  );
}

function SectionHeader({
  group,
  label,
  count,
  expanded,
  onToggle,
  selected = false,
  onSelect,
  level = 1,
  dropRef,
  framed = false,
}: {
  /** Which files a right-click on it acts on (D52). */
  group: string;
  label: string;
  count: number;
  expanded: boolean;
  onToggle: () => void;
  /** Shown on the right (D126). */
  selected?: boolean;
  /** Series and seasons: the row beside the chevron shows them on the right, the chevron alone
   * collapses (D126). Without it (Movies) the whole row collapses, as before. */
  onSelect?: () => void;
  level?: 1 | 2;
  /** A drop zone for subtitles from the sidebar (a season, D60). */
  dropRef?: (el: Element | null) => void;
  /** A drop would land here. */
  framed?: boolean;
}) {
  const Chevron = expanded ? ChevronDown : ChevronRight;
  const text =
    level === 1 ? "text-xs font-bold tracking-wide text-foreground uppercase" : "text-xs font-semibold text-muted-foreground";
  const focus = "focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring";
  if (onSelect === undefined) {
    return (
      <button
        type="button"
        ref={dropRef}
        data-group={group}
        onClick={onToggle}
        aria-expanded={expanded}
        className={cn(
          framed && DROP_FRAME,
          "flex w-full items-center gap-1.5 rounded-md py-1 pr-2 text-left hover:bg-accent",
          focus,
          level === 1 ? "pl-1" : "pl-4",
          text,
        )}
      >
        <Chevron className="h-3.5 w-3.5 shrink-0" aria-hidden />
        <span className="truncate">{label}</span>
        <span className="ml-auto font-normal text-muted-foreground tabular-nums">{count}</span>
      </button>
    );
  }
  return (
    <div
      ref={dropRef}
      data-group={group}
      className={cn(
        "flex w-full items-center rounded-md border border-transparent",
        level === 1 ? "pl-0.5" : "pl-3.5",
        selected && "border-primary/50 bg-primary/10",
        framed && DROP_FRAME,
      )}
    >
      <button
        type="button"
        onClick={onToggle}
        aria-expanded={expanded}
        aria-label={`${expanded ? "Collapse" : "Expand"} ${label}`}
        title={expanded ? "Collapse" : "Expand"}
        className={cn("flex h-6 w-5 shrink-0 items-center justify-center rounded-md hover:bg-accent", focus, text)}
      >
        <Chevron className="h-3.5 w-3.5" aria-hidden />
      </button>
      <button
        type="button"
        onClick={onSelect}
        aria-pressed={selected}
        title={`Show all episodes of ${label}`}
        className={cn(
          "flex min-w-0 flex-1 items-center gap-1.5 rounded-md py-1 pr-2 pl-1 text-left hover:bg-accent",
          focus,
          text,
          selected && "text-foreground",
        )}
      >
        <span className="truncate">{label}</span>
        <span className="ml-auto font-normal text-muted-foreground tabular-nums">{count}</span>
      </button>
    </div>
  );
}

/** The second line of a row: the remux state of an analysed file if it has one, else its status. */
export function FileLine({
  file,
  work,
  analysing,
}: {
  file: LibraryFile_Serialize;
  work: FileWork_Serialize | undefined;
  analysing: boolean;
}) {
  return file.status.status !== "ready" || work === undefined ? (
    <FileStatusLine status={file.status} analysing={analysing} uncertainMatch={file.facts.tmdbUncertain} />
  ) : (
    <RemuxStateLine work={work} />
  );
}

/** A file's status as the list and the details heading show it (D49). */
export function FileStatusLine({
  status,
  analysing,
  uncertainMatch,
  quiet = false,
}: {
  status: FileStatus_Serialize;
  analysing: boolean;
  /** TMDB's match is uncertain (ta_01): shown so it can be checked without opening the file. */
  uncertainMatch: boolean;
  /** Without the warnings: the details heading, whose page says them in full. */
  quiet?: boolean;
}) {
  switch (status.status) {
    case "pending":
      return analysing ? (
        <span className="flex items-center gap-1.5 text-xs text-muted-foreground">
          <LoaderCircle className="h-3.5 w-3.5 shrink-0 animate-spin text-primary" aria-hidden />
          Analysing…
        </span>
      ) : (
        <span className="flex items-center gap-1.5 text-xs text-muted-foreground">
          <Clock className="h-3.5 w-3.5 shrink-0" aria-hidden />
          Not analysed
        </span>
      );
    case "ready":
      return (
        <span className="flex min-w-0 items-center gap-1.5 text-xs text-muted-foreground tabular-nums">
          <CircleCheck className="h-3.5 w-3.5 shrink-0 text-success" aria-hidden />
          {status.tracks.length} {status.tracks.length === 1 ? "track" : "tracks"}
          {!quiet && status.proposal.unknownLanguages.length > 0 && (
            // Inventar 6.6: a kept track without a language; the warning above the tracks says which.
            <span
              className="flex shrink-0 items-center gap-1 text-warning"
              title="A kept track has no language; it is remuxed as undetermined. Set the language if you know it."
            >
              <TriangleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
              language unknown
            </span>
          )}
          {!quiet && uncertainMatch && (
            <span
              className="flex shrink-0 items-center gap-1 text-warning"
              title="TMDB's match is uncertain; its original language decides the proposal. Check it under TMDB in the details."
            >
              <TriangleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
              TMDB uncertain
            </span>
          )}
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
