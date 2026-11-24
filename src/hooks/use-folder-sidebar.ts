import { useCallback, useEffect, useRef, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import {
  commands,
  events,
  type EntryKind,
  type Favorite,
  type FavoriteListing,
  type FolderEntry,
  type FolderSidebar_Serialize,
  type MoveDirection,
} from "@/bindings";
import { messageOf, unwrap } from "@/lib/backend";
import {
  FILTERABLE_KINDS,
  ancestorPaths,
  cacheLook,
  clampWidth,
  createRequestGate,
  initialSidebar,
  parentPath,
  pathParts,
  trashMessage,
} from "@/lib/folder-sidebar";
import { showToast } from "@/lib/toasts";

/** A folder of a favorite; `relPath` "" is the favorite itself. */
export type Place = { favoriteId: number; relPath: string };

/** True if both name the same folder, e.g. a change event (D57) and the folder shown. */
export function samePlace(a: Place | null, b: Place | null): boolean {
  return (
    a !== null &&
    b !== null &&
    a.favoriteId === b.favoriteId &&
    pathParts(a.relPath).join("/") === pathParts(b.relPath).join("/")
  );
}

type ListResult = Awaited<ReturnType<typeof commands.listFavoriteFolder>>;

/**
 * The folder sidebar (D37): the favorites, the folder open in it, and how it looks. Reading a
 * folder never stops the window: the newest click wins, and a late answer for a folder left
 * since is dropped. A favorite whose drive does not answer is marked until it answers again.
 */
export function useFolderSidebar() {
  const [favorites, setFavorites] = useState<Favorite[]>([]);
  // Open and width from the last start, so the first paint does not jump (D37).
  const [sidebar, setSidebar] = useState<FolderSidebar_Serialize>(initialSidebar);
  const [ready, setReady] = useState(false);
  // What is open, or being opened.
  const [place, setPlace] = useState<Place | null>(null);
  const [listing, setListing] = useState<FavoriteListing | null>(null);
  const [loading, setLoading] = useState(false);
  const [listError, setListError] = useState<string | null>(null);
  const [unreachable, setUnreachable] = useState<ReadonlySet<number>>(new Set());
  // A failed action (adding a favorite, opening the file manager …).
  const [error, setError] = useState<string | null>(null);
  const [filter, setFilter] = useState("");

  const gate = useRef(createRequestGate());
  // Visited folders, for the back and forward mouse buttons.
  const history = useRef<{ places: Place[]; index: number }>({ places: [], index: -1 });
  // The newest look, so quick changes in a row build on each other.
  const latestSidebar = useRef(sidebar);

  /** Shows a look and remembers open and width for the next first paint. */
  const showSidebar = useCallback((look: FolderSidebar_Serialize) => {
    latestSidebar.current = look;
    setSidebar(look);
    cacheLook(look);
  }, []);

  const markReachable = useCallback((id: number, reachable: boolean) => {
    setUnreachable((current) => {
      if (current.has(id) === !reachable) return current;
      const next = new Set(current);
      if (reachable) next.delete(id);
      else next.add(id);
      return next;
    });
  }, []);

  /**
   * Opens `target`. `record` adds it to the visited folders; `fallBack` opens the favorite itself
   * when a remembered folder inside it is gone. `quiet` (a change in the folder, D57) keeps the
   * name filter and shows no spinner: the list only takes the new state.
   */
  const load = useCallback(
    async (target: Place, { record = true, fallBack = false, quiet = false } = {}) => {
      const request = gate.current.next();
      if (!quiet) {
        setLoading(true);
        setFilter("");
      }
      setListError(null);
      if (record) {
        const { places, index } = history.current;
        if (places.length === 0) {
          // The first folder since the start, often a remembered subfolder: the folders above it
          // come first, so "back" goes up to where it was entered from (the history is not kept
          // across a restart).
          const above = ancestorPaths(target.relPath).map((relPath) => ({ favoriteId: target.favoriteId, relPath }));
          history.current = { places: [...above, target], index: above.length };
        } else if (!samePlace(places[index] ?? null, target)) {
          history.current = { places: [...places.slice(0, index + 1), target], index: index + 1 };
        }
      }
      let current = target;
      let mayFallBack = fallBack;
      for (;;) {
        setPlace(current);
        const result: ListResult = await commands
          .listFavoriteFolder(current.favoriteId, current.relPath)
          .catch(
            (e: unknown): ListResult => ({
              status: "error",
              error: { kind: "internal", message: `Reading the folder failed: ${String(e)}` },
            }),
          );
        // A newer click took over meanwhile: this answer is not shown.
        if (!gate.current.isCurrent(request)) return;
        if (result.status === "ok") {
          const data = result.data;
          setListing(data);
          setPlace({ favoriteId: data.favoriteId, relPath: data.relPath });
          setLoading(false);
          markReachable(current.favoriteId, true);
          setFavorites((list) =>
            list.map((f) => (f.id === data.favoriteId ? { ...f, lastRelPath: data.relPath } : f)),
          );
          return;
        }
        // The remembered folder is gone: the favorite itself instead (idea 4 of D37).
        if (mayFallBack && current.relPath !== "" && result.error.kind === "io") {
          current = { favoriteId: current.favoriteId, relPath: "" };
          mayFallBack = false;
          continue;
        }
        setListing(null);
        setLoading(false);
        setListError(result.error.message);
        if (result.error.kind === "io") markReachable(current.favoriteId, false);
        return;
      }
    },
    [markReachable],
  );

  /** Saves a change of the look; shown at once, then as the backend kept it. */
  const saveSidebar = useCallback((patch: Partial<FolderSidebar_Serialize>) => {
    const next = { ...latestSidebar.current, ...patch };
    showSidebar(next);
    unwrap(() => commands.setFolderSidebar(next), "The folder sidebar could not be saved")
      .then((kept) => {
        // Only the answer to the last change counts.
        if (latestSidebar.current !== next) return;
        showSidebar(kept);
      })
      .catch((e: unknown) => setError(messageOf(e)));
  }, [showSidebar]);

  const openFavorite = useCallback(
    (list: Favorite[], id: number) => {
      const favorite = list.find((f) => f.id === id);
      if (favorite) void load({ favoriteId: id, relPath: favorite.lastRelPath }, { fallBack: true });
    },
    [load],
  );

  useEffect(() => {
    let active = true;
    Promise.all([
      unwrap(commands.favoriteFolders, "The favorite folders could not be read"),
      unwrap(commands.folderSidebar, "The folder sidebar could not be read"),
    ])
      .then(([list, look]) => {
        if (!active) return;
        setFavorites(list);
        showSidebar(look);
        setReady(true);
        // The favorite open last, else the first.
        const id = list.some((f) => f.id === look.activeFavorite) ? look.activeFavorite : list[0]?.id;
        if (look.open && id !== undefined && id !== null) openFavorite(list, id);
      })
      .catch((e: unknown) => {
        if (!active) return;
        setError(messageOf(e));
        setReady(true);
      });
    return () => {
      active = false;
    };
  }, [openFavorite, showSidebar]);

  const selectFavorite = (id: number) => {
    openFavorite(favorites, id);
    saveSidebar({ activeFavorite: id });
  };

  /** Shows or hides the sidebar; shown, it opens the favorite it had. */
  const setOpen = (shown: boolean) => {
    saveSidebar({ open: shown });
    if (shown && place === null && favorites.length > 0) {
      const id = favorites.some((f) => f.id === sidebar.activeFavorite)
        ? (sidebar.activeFavorite as number)
        : favorites[0].id;
      openFavorite(favorites, id);
    }
  };

  /** Opens the sidebar on favorite `id` (from the narrow rail). */
  const openOn = (id: number) => {
    saveSidebar({ open: true, activeFavorite: id });
    openFavorite(favorites, id);
  };

  const openEntry = (entry: FolderEntry) => {
    // A folder, or an archive, which opens like one (D59, D61); the sidebar offers only those it can open.
    if (place && (entry.kind === "directory" || entry.kind === "archive"))
      void load({ favoriteId: place.favoriteId, relPath: entry.relPath });
  };

  const navigateTo = (relPath: string) => {
    if (place) void load({ favoriteId: place.favoriteId, relPath });
  };

  const goUp = () => {
    if (place && pathParts(place.relPath).length > 0) navigateTo(parentPath(place.relPath));
  };

  const goHistory = (step: -1 | 1) => {
    const { places, index } = history.current;
    const target = places[index + step];
    if (!target || !favorites.some((f) => f.id === target.favoriteId)) return;
    history.current = { places, index: index + step };
    void load(target, { record: false });
  };

  const refresh = () => {
    if (place) void load(place, { record: false });
  };

  // A change in the folder shown (the backend watches it, D57) lists it again; an event of a
  // folder left meanwhile is ignored.
  const shownPlace = useRef(place);
  shownPlace.current = place;
  useEffect(() => {
    const stop = events.folderChanged.listen((event) => {
      const current = shownPlace.current;
      if (current !== null && samePlace(event.payload, current)) {
        void load(current, { record: false, quiet: true });
      }
    });
    return () => {
      void stop.then((unlisten) => unlisten());
    };
  }, [load]);

  const addFavorite = async () => {
    setError(null);
    let picked: string | string[] | null;
    try {
      picked = await open({ directory: true, multiple: false, title: "Add a favorite folder" });
    } catch (e: unknown) {
      setError(`The folder dialog could not open: ${String(e)}`);
      return;
    }
    if (typeof picked !== "string") return;
    const path = picked;
    try {
      const before = new Set(favorites.map((f) => f.id));
      const list = await unwrap(() => commands.addFavoriteFolder(path), "Adding the favorite failed");
      setFavorites(list);
      const added = list.find((f) => !before.has(f.id));
      if (added) {
        saveSidebar({ open: true, activeFavorite: added.id });
        openFavorite(list, added.id);
      }
    } catch (e: unknown) {
      setError(messageOf(e));
    }
  };

  const changeFavorites = async (change: () => ReturnType<typeof commands.favoriteFolders>, failed: string) => {
    setError(null);
    try {
      const list = await unwrap(change, failed);
      setFavorites(list);
      return list;
    } catch (e: unknown) {
      setError(messageOf(e));
      return null;
    }
  };

  const renameFavorite = (id: number, label: string) =>
    void changeFavorites(() => commands.renameFavoriteFolder(id, label), "Renaming the favorite failed");

  const moveFavorite = (id: number, direction: MoveDirection) =>
    void changeFavorites(() => commands.moveFavoriteFolder(id, direction), "Moving the favorite failed");

  const removeFavorite = async (id: number) => {
    const list = await changeFavorites(() => commands.removeFavoriteFolder(id), "Removing the favorite failed");
    if (list === null || place?.favoriteId !== id) return;
    // The open favorite is gone: drop its folder and open the first one left.
    gate.current.next();
    history.current = { places: [], index: -1 };
    setPlace(null);
    setListing(null);
    setListError(null);
    setLoading(false);
    saveSidebar({ activeFavorite: list[0]?.id ?? null });
    if (list.length > 0) openFavorite(list, list[0].id);
  };

  const toggleKind = (kind: EntryKind) => {
    const kinds = sidebar.visibleKinds.includes(kind)
      ? sidebar.visibleKinds.filter((k) => k !== kind)
      : [...sidebar.visibleKinds, kind];
    saveSidebar({ visibleKinds: kinds.length > 0 ? kinds : FILTERABLE_KINDS });
  };

  const act = (action: () => ReturnType<typeof commands.openFavoriteFolder>, failed: string) => {
    setError(null);
    unwrap(action, failed).catch((e: unknown) => setError(messageOf(e)));
  };

  /**
   * Moves entries of the shown folder to the Recycle Bin (D58), without asking, as in the old app;
   * the toast says what moved and what not, then the folder shows its new state.
   */
  const trash = async (items: FolderEntry[]) => {
    if (!place || items.length === 0) return;
    if (listing !== null && !listing.canTrash) {
      showToast(
        listing.inArchive
          ? "Entries inside archives cannot be removed."
          : "Network folders have no Recycle Bin: delete in the file manager instead.",
        "warning",
      );
      return;
    }
    const shownPlace = place;
    try {
      const result = await unwrap(
        () => commands.trashFavoriteEntries(shownPlace.favoriteId, items.map((e) => e.relPath)),
        "Moving to the Recycle Bin failed",
      );
      const message = trashMessage(result);
      showToast(message.text, message.tone);
    } catch (e: unknown) {
      showToast(messageOf(e), "warning");
    }
    void load(shownPlace, { record: false, quiet: true });
  };

  const revealEntry = (entry: FolderEntry) => {
    if (place) act(() => commands.revealFavoriteEntry(place.favoriteId, entry.relPath), "Showing the file failed");
  };

  const openInFileManager = () => {
    if (place) act(() => commands.openFavoriteFolder(place.favoriteId, place.relPath), "Opening the folder failed");
  };

  const activeFavorite = favorites.find((f) => f.id === (place?.favoriteId ?? sidebar.activeFavorite)) ?? null;
  // The folder shown: only the answer for what is open (a refresh keeps it while it reloads).
  const shown = listing !== null && samePlace({ favoriteId: listing.favoriteId, relPath: listing.relPath }, place)
    ? listing
    : null;

  return {
    ready,
    favorites,
    sidebar,
    place,
    activeFavorite,
    listing: shown,
    loading,
    listError,
    unreachable,
    error,
    dismissError: () => setError(null),
    filter,
    setFilter,
    selectFavorite,
    setOpen,
    openOn,
    openEntry,
    navigateTo,
    goUp,
    goBack: () => goHistory(-1),
    goForward: () => goHistory(1),
    refresh,
    addFavorite,
    renameFavorite,
    moveFavorite,
    removeFavorite,
    toggleKind,
    showAllKinds: () => saveSidebar({ visibleKinds: FILTERABLE_KINDS }),
    toggleSort: () => saveSidebar({ sort: sidebar.sort === "name" ? "newest" : "name" }),
    commitWidth: (width: number) => saveSidebar({ width: clampWidth(width) }),
    revealEntry,
    trash,
    openInFileManager,
  };
}

export type FolderSidebarState = ReturnType<typeof useFolderSidebar>;
