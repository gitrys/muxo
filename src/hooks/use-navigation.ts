import { useCallback, useState } from "react";
import { type LibraryFile_Serialize } from "@/bindings";
import { type AppTab } from "@/components/app-tabs";
import { type SettingsPage } from "@/components/settings/settings-view";
import { findGroup, groupTitle } from "@/lib/group-view";
import type { TrackReveal } from "@/lib/linked";
import {
  EMPTY_HISTORY,
  jumped,
  lastPlace,
  placeHere,
  placeName,
  wentBack,
  wentForward,
  type NavHistory,
  type OpenDialog,
  type Place,
} from "@/lib/navigation";
import { useMouseHistory } from "@/hooks/use-mouse-history";
import type { MainSelection } from "@/hooks/use-main-selection";
import type { MainDialogsState } from "@/hooks/use-main-dialogs";

/**
 * Where the user is and the links between the places (D54 addendum, D80): the tab, the page of the
 * settings, what a link scrolls to, and the way back and forward, also by the mouse's side buttons.
 */
export function useNavigation(files: LibraryFile_Serialize[], main: MainSelection, dialogs: MainDialogsState) {
  const [tab, setTab] = useState<AppTab>("main");
  // The links followed, to go back and forward through (D54 addendum, D80).
  const [history, setHistory] = useState<NavHistory>(EMPTY_HISTORY);
  // Kept here, so the chosen settings page stays when the tab changes.
  const [settingsPage, setSettingsPage] = useState<SettingsPage>("profiles");
  // A section of Settings to scroll to once shown, e.g. from a notice (D46); a card of the Tools
  // view likewise (D80).
  const [settingsAnchor, setSettingsAnchor] = useState<string | null>(null);
  const [toolsAnchor, setToolsAnchor] = useState<string | null>(null);
  /** A tab chosen by the user (or a drop): the way back of a link no longer applies. */
  const showTab = useCallback((next: AppTab) => {
    setHistory(EMPTY_HISTORY);
    setTab(next);
  }, []);

  // Jumps by a link and the way back and forward (D54 addendum, D80).
  /** Where the user is now, as a place to come back to. */
  function currentPlace(): Place {
    return placeHere(tab, main.view, settingsPage, main.selectedPath, main.selectedGroup);
  }

  /**
   * The file in Main (with a track to show again, a dialog to open again) as a place; by default
   * inside the series or season shown now, so the way back leads there again (D126).
   */
  function fromFile(
    path: string | null,
    track: TrackReveal | null,
    dialog: OpenDialog | null,
    group: string | null = main.selectedGroup,
  ): Place {
    return { tab: "main", view: "files", path, track, dialog, group };
  }

  /** Shows a place; a file no longer listed leaves Main as it is, a dialog of it stays closed. */
  function goTo(place: Place) {
    if (place.tab === "settings") {
      setSettingsPage(place.page);
      setSettingsAnchor(place.anchor);
      setTab("settings");
      return;
    }
    // These tabs keep their own state; showing them is enough.
    if (place.tab === "subtitles" || place.tab === "online" || place.tab === "audio") {
      setTab(place.tab);
      return;
    }
    setTab("main");
    if (place.view === "tools") {
      main.setView("tools");
      setToolsAnchor(place.anchor);
      return;
    }
    main.setView("files");
    const listed = (path: string) => files.some((f) => f.path === path);
    if (place.group !== null && findGroup(files, place.group) !== null) {
      main.showGroup(place.group);
      if (place.path !== null && place.track !== null && listed(place.path)) {
        main.showTrack(place.path, place.track, true);
      }
    } else if (place.path !== null && listed(place.path)) {
      main.changeSelection(place.path, { ids: new Set(), anchor: place.path });
      if (place.track !== null) main.showTrack(place.path, place.track, false);
    }
    const dialog = place.dialog;
    if (dialog?.kind === "language" && dialog.paths.some(listed)) dialogs.setLanguageFor(dialog.paths.filter(listed));
    if (dialog?.kind === "sync" && listed(dialog.path)) dialogs.setSyncFor({ path: dialog.path, trackId: dialog.trackId });
  }

  /** Follows a link to `target`; back leads to `from` (by default where the user is now). */
  function jump(target: Place, from: Place = currentPlace()) {
    setHistory((h) => jumped(h, from));
    goTo(target);
  }

  function goBack() {
    const step = wentBack(history, currentPlace());
    if (step === null) return;
    setHistory(step.history);
    goTo(step.to);
  }

  function goForward() {
    const step = wentForward(history, currentPlace());
    if (step === null) return;
    setHistory(step.history);
    goTo(step.to);
  }

  useMouseHistory(goBack, goForward);
  const backTo = lastPlace(history.back);
  const back =
    backTo === undefined
      ? null
      : {
          name: placeName(
            backTo,
            (path) => {
              const file = files.find((f) => f.path === path);
              return file ? file.title.title || file.name : null;
            },
            (id) => {
              const group = findGroup(files, id);
              return group === null ? null : groupTitle(group);
            },
          ),
          onBack: goBack,
        };

  return {
    tab,
    showTab,
    settingsPage,
    setSettingsPage,
    settingsAnchor,
    clearSettingsAnchor: () => setSettingsAnchor(null),
    toolsAnchor,
    clearToolsAnchor: () => setToolsAnchor(null),
    jump,
    fromFile,
    back,
  };
}

export type Navigation = ReturnType<typeof useNavigation>;
