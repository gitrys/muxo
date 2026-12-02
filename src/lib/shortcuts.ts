/**
 * The keyboard shortcuts of Muxo (Inventar 11.5, D32): one list for what the keys do and for the
 * overview in Settings › Keyboard, so the two cannot drift apart. The file list and the track
 * table read their keys from here; the overview also lists keys of fields and tabs, which follow
 * the usual behaviour of such controls.
 */

/** A key with its modifiers; Ctrl also stands for Cmd. A missing modifier must not be held. */
export type KeyCombo = { key: string; ctrl?: boolean; alt?: boolean; shift?: boolean };

export type KeyLike = { key: string; altKey: boolean; ctrlKey: boolean; metaKey: boolean; shiftKey: boolean };

export type Shortcut<A extends string> = {
  action: A;
  keys: KeyCombo[];
  description: string;
};

/** True if the event is the combination: the same key (any case) and exactly its modifiers. */
export function matches(event: KeyLike, combo: KeyCombo): boolean {
  return (
    event.key.toLowerCase() === combo.key.toLowerCase() &&
    (event.ctrlKey || event.metaKey) === (combo.ctrl ?? false) &&
    event.altKey === (combo.alt ?? false) &&
    event.shiftKey === (combo.shift ?? false)
  );
}

/** The action of the first shortcut one of whose combinations the event is, else `null`. */
export function actionOf<A extends string>(shortcuts: readonly Shortcut<A>[], event: KeyLike): A | null {
  return shortcuts.find((shortcut) => shortcut.keys.some((combo) => matches(event, combo)))?.action ?? null;
}

const ARIA_KEY: Record<string, string> = { " ": "Space" };

/** The shortcuts for `aria-keyshortcuts`, e.g. "ArrowUp Control+L". */
export function ariaShortcuts(shortcuts: readonly Shortcut<string>[]): string {
  return shortcuts
    .flatMap((shortcut) => shortcut.keys)
    .map((combo) => {
      const key = ARIA_KEY[combo.key] ?? (combo.key.length === 1 ? combo.key.toUpperCase() : combo.key);
      return [combo.ctrl && "Control", combo.alt && "Alt", combo.shift && "Shift", key].filter(Boolean).join("+");
    })
    .join(" ");
}

const SHOWN_KEY: Record<string, string> = {
  " ": "Space",
  ArrowUp: "↑",
  ArrowDown: "↓",
  ArrowLeft: "←",
  ArrowRight: "→",
  Escape: "Esc",
};

/** A combination as shown, as its keys: `["Ctrl", "L"]`. */
export function shownKeys(combo: KeyCombo): string[] {
  const key = SHOWN_KEY[combo.key] ?? (combo.key.length === 1 ? combo.key.toUpperCase() : combo.key);
  return [combo.ctrl ? "Ctrl" : null, combo.alt ? "Alt" : null, combo.shift ? "Shift" : null, key].filter(
    (part) => part !== null,
  );
}

/** What a key does on a focused row of the file list. */
export type FileListAction =
  | "previous"
  | "next"
  | "extendUp"
  | "extendDown"
  | "selectAll"
  | "clearSelection"
  | "remove";

export const FILE_LIST_SHORTCUTS: readonly Shortcut<FileListAction>[] = [
  { action: "previous", keys: [{ key: "ArrowUp" }], description: "Previous file" },
  { action: "next", keys: [{ key: "ArrowDown" }], description: "Next file" },
  { action: "extendUp", keys: [{ key: "ArrowUp", shift: true }], description: "Extend the selection up" },
  { action: "extendDown", keys: [{ key: "ArrowDown", shift: true }], description: "Extend the selection down" },
  { action: "selectAll", keys: [{ key: "a", ctrl: true }], description: "Select all files" },
  { action: "clearSelection", keys: [{ key: "Escape" }], description: "Clear the selection" },
  {
    action: "remove",
    keys: [{ key: "Delete" }],
    description: "Remove the selected files from the list (press twice while Ask before removing is on; the files stay on disk)",
  },
];

/** Undo and redo of the user's changes in the Main tab (D63). */
export type HistoryAction = "undo" | "redo";

export const HISTORY_SHORTCUTS: readonly Shortcut<HistoryAction>[] = [
  { action: "undo", keys: [{ key: "z", ctrl: true }], description: "Undo the last change to the tracks or a language" },
  {
    action: "redo",
    keys: [
      { key: "y", ctrl: true },
      { key: "z", ctrl: true, shift: true },
    ],
    description: "Redo the change undone last",
  },
];

/** One line of the overview: keys (or a click) and what they do. */
export type OverviewLine = { keys: string[][]; description: string };

function linesOf(shortcuts: readonly Shortcut<string>[]): OverviewLine[] {
  return shortcuts.map((shortcut) => ({ keys: shortcut.keys.map(shownKeys), description: shortcut.description }));
}

/** Everything the overview shows, by area. */
export const SHORTCUT_OVERVIEW: { area: string; lines: OverviewLine[] }[] = [
  {
    // Interface zoom (D78), handled in use-zoom-input.ts; also in text fields.
    area: "Whole app",
    lines: [
      { keys: [["Ctrl", "Mouse wheel"]], description: "Zoom the interface in or out" },
      { keys: [["Ctrl", "+"], ["Ctrl", "−"]], description: "Zoom the interface in or out" },
      { keys: [["Ctrl", "0"]], description: "Zoom back to 100 %" },
      // The links followed (D80), handled in use-mouse-history.ts; the folder sidebar has its own.
      {
        keys: [["Mouse back"], ["Mouse forward"]],
        description: "Back to where a link was followed, and forward again (in the folder sidebar: its folders)",
      },
    ],
  },
  {
    area: "Tabs",
    lines: [{ keys: [["←"], ["→"]], description: "Switch between the tabs (when a tab has the focus)" }],
  },
  {
    // Across all files, also when the list has no focus; not in text fields, dialogs or menus.
    area: "Main tab",
    lines: linesOf(HISTORY_SHORTCUTS),
  },
  {
    area: "File list",
    lines: [
      ...linesOf(FILE_LIST_SHORTCUTS),
      { keys: [["Ctrl", "Click"]], description: "Add a file to the selection or take it out" },
      { keys: [["Shift", "Click"]], description: "Select the files from the last one clicked" },
    ],
  },
  {
    // The keys of the folder sidebar (D37, D44), handled in folder-sidebar.tsx.
    area: "Folder sidebar (the list has the focus)",
    lines: [
      { keys: [["↑"], ["↓"], ["Home"], ["End"]], description: "Move; with Shift the selection grows" },
      { keys: [["Ctrl", "A"]], description: "Select all entries" },
      { keys: [["Esc"]], description: "Clear the selection" },
      { keys: [["Enter"], ["Double-click"]], description: "Open a folder, or add the selected videos to the list" },
      { keys: [["Alt", "Enter"]], description: "Add the selected subtitles to the file open on the right" },
      { keys: [["Backspace"]], description: "Up one folder" },
      { keys: [["Delete"]], description: "Move the selected entries to the Recycle Bin" },
      { keys: [["Shift", "F10"], ["Menu"]], description: "Open the menu of the entry (or right-click)" },
      { keys: [["A–Z"]], description: "Jump to the name that starts with the letters typed" },
    ],
  },
  {
    area: "Fields in the track table",
    lines: [
      { keys: [["Enter"]], description: "Save the name or language" },
      { keys: [["Esc"]], description: "Cancel" },
    ],
  },
  {
    area: "TMDB search",
    lines: [
      { keys: [["Enter"]], description: "Search" },
      { keys: [["Esc"]], description: "Close the search" },
    ],
  },
];
