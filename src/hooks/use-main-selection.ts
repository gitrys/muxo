import { useCallback, useEffect, useRef, useState } from "react";
import { type LibraryFile_Serialize } from "@/bindings";
import { findGroup } from "@/lib/group-view";
import type { TrackReveal } from "@/lib/linked";
import { EMPTY_SELECTION, forgetRemoved, removedPaths, type MultiSelection } from "@/lib/selection";

/**
 * What Main shows (D126): the files or the tools, one file, several, or a series or season, and
 * the track to show again after a way back. A file that leaves the list leaves the selection too.
 */
export function useMainSelection(files: LibraryFile_Serialize[]) {
  const [view, setView] = useState<"files" | "tools">("files");
  const [selectedPath, setSelectedPath] = useState<string | null>(null);
  // A series or season shown on the right instead of one file (D126).
  const [selectedGroup, setSelectedGroup] = useState<string | null>(null);
  // The bulk editor instead of the episodes (D128), the default for a series or season (D128
  // addendum); the choice stays while Muxo runs, also when another season is opened.
  const [bulkEdit, setBulkEdit] = useState(true);
  const [selection, setSelection] = useState<MultiSelection>(EMPTY_SELECTION);
  // The track to show again once back (D80).
  const [reveal, setReveal] = useState<{ path: string; track: TrackReveal } | null>(null);
  const clearReveal = useCallback(() => setReveal(null), []);
  // Mounts the series or season view anew when "Show in Main" shows a track in it (UI audit P8).
  const [groupMount, setGroupMount] = useState(0);
  // Files that left the list leave the current file and the selection, in the state itself, not
  // only when shown: else they came back selected when added again, and an add did not show the
  // first new file because something still counted as selected (ta_01, D35).
  const [listedFiles, setListedFiles] = useState(files);
  if (listedFiles !== files) {
    setListedFiles(files);
    const kept = forgetRemoved(selectedPath, selection, removedPaths(listedFiles, files));
    if (kept.current !== selectedPath) setSelectedPath(kept.current);
    if (kept.selection !== selection) setSelection(kept.selection);
    if (selectedGroup !== null && findGroup(files, selectedGroup) === null) setSelectedGroup(null);
  }
  // Whether the detail pane is empty now, read after an add (ta_01).
  const nothingSelected = useRef(true);
  useEffect(() => {
    nothingSelected.current = selectedPath === null && selection.ids.size === 0 && selectedGroup === null;
  }, [selectedPath, selection, selectedGroup]);
  // After adding, the first new file is shown, unless the user already looks at one (ta_01).
  const showAdded = useCallback((first: string | null) => {
    if (first === null || !nothingSelected.current) return;
    setView("files");
    setSelectedPath(first);
    setSelection({ ids: new Set(), anchor: first });
  }, []);
  function changeSelection(path: string | null, next: MultiSelection) {
    setView("files");
    // Esc or a click into the empty list clear a selection; a shown series or season stays then.
    if (path !== null || next.ids.size > 0) setSelectedGroup(null);
    setSelectedPath(path);
    setSelection(next);
  }

  /** Shows a series or season on the right instead of a file (D126). */
  function showGroup(id: string) {
    setView("files");
    setSelectedGroup(id);
    setSelectedPath(null);
    setSelection(EMPTY_SELECTION);
  }

  /** Shows a track of the file shown, or of an episode of the series or season shown. */
  function showTrack(path: string, track: TrackReveal, inGroup: boolean) {
    setReveal({ path, track });
    if (!inGroup) return;
    // That episode open, in the episodes, not the bulk editor.
    setBulkEdit(false);
    setGroupMount((n) => n + 1);
  }

  return {
    view,
    setView,
    selectedPath,
    selectedGroup,
    selection,
    setSelection,
    changeSelection,
    showGroup,
    showAdded,
    bulkEdit,
    setBulkEdit,
    reveal,
    clearReveal,
    showTrack,
    groupMount,
  };
}

export type MainSelection = ReturnType<typeof useMainSelection>;
