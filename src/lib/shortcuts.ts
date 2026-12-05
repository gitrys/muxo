/**
 * The keyboard shortcuts of Muxo (Inventar 11.5, D32): one list for what the keys do and for the
 * overview in Settings › Keyboard, so the two cannot drift apart. The file list and the track
 * table read their keys from here; the overview also lists keys of fields and tabs, which follow
 * the usual behaviour of such controls.
 */

/**
 * A key with its modifiers; Ctrl also stands for Cmd. A missing modifier must not be held.
 * `typed`: the character typed counts, not the key (D147): Shift and AltGr (Ctrl+Alt) may be
 * held, as `:` is Shift+. and `[` is AltGr+8 on a German keyboard; Ctrl or Alt alone may not.
 */
export type KeyCombo = { key: string; ctrl?: boolean; alt?: boolean; shift?: boolean; typed?: boolean };

export type KeyLike = { key: string; altKey: boolean; ctrlKey: boolean; metaKey: boolean; shiftKey: boolean };

export type Shortcut<A extends string> = {
  action: A;
  keys: KeyCombo[];
  description: string;
};

/** True if the event is the combination: the same key (any case) and exactly its modifiers. */
export function matches(event: KeyLike, combo: KeyCombo): boolean {
  if (combo.typed === true) {
    const ctrl = event.ctrlKey || event.metaKey;
    return event.key.toLowerCase() === combo.key.toLowerCase() && ctrl === event.altKey;
  }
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

/** What a key does in the Audio sync tab (D147), as in the user's two-mpv test script. */
export type AudioSyncAction =
  | "play"
  | "back"
  | "ahead"
  | "farAhead"
  | "farBack"
  | "hearReference"
  | "hearTrackToAdd"
  | "hearBoth"
  | "loop"
  | "minus1"
  | "plus1"
  | "minus10"
  | "plus10"
  | "minus100"
  | "plus100";

const typed = (key: string): KeyCombo[] => [{ key, typed: true }];

export const AUDIO_SYNC_SHORTCUTS: readonly Shortcut<AudioSyncAction>[] = [
  { action: "play", keys: [{ key: " " }], description: "Play or pause" },
  { action: "back", keys: [{ key: "ArrowLeft" }], description: "The line 5 s back" },
  { action: "ahead", keys: [{ key: "ArrowRight" }], description: "The line 5 s ahead" },
  { action: "farAhead", keys: [{ key: "ArrowUp" }], description: "The line 30 s ahead" },
  { action: "farBack", keys: [{ key: "ArrowDown" }], description: "The line 30 s back" },
  { action: "hearReference", keys: typed("1"), description: "Hear the reference" },
  { action: "hearTrackToAdd", keys: typed("2"), description: "Hear the other release" },
  { action: "hearBoth", keys: typed("3"), description: "Hear both" },
  { action: "loop", keys: typed("l"), description: "Loop the marked stretch, or not" },
  { action: "minus1", keys: typed(";"), description: "Offset −1 ms" },
  { action: "plus1", keys: typed(":"), description: "Offset +1 ms" },
  { action: "minus10", keys: typed(","), description: "Offset −10 ms" },
  { action: "plus10", keys: typed("."), description: "Offset +10 ms" },
  { action: "minus100", keys: typed("["), description: "Offset −100 ms" },
  { action: "plus100", keys: typed("]"), description: "Offset +100 ms" },
];

/** The key that moves the offset by `step` ms (D147), for tooltips; `null` for a step without one. */
export function offsetKeyOf(step: number): string | null {
  const action = `${step < 0 ? "minus" : "plus"}${Math.abs(step)}`;
  return AUDIO_SYNC_SHORTCUTS.find((shortcut) => shortcut.action === action)?.keys[0]?.key ?? null;
}

/** The keys of `actions`, as shown. */
function keysOf(shortcuts: readonly Shortcut<string>[], actions: readonly string[]): string[][] {
  return actions.flatMap((action) => shortcuts.find((s) => s.action === action)?.keys.map(shownKeys) ?? []);
}

/** The legend of the Audio sync tab and its part of the overview: keys that belong together on one line. */
export const AUDIO_SYNC_LEGEND: { actions: AudioSyncAction[]; description: string }[] = [
  { actions: ["play"], description: "Play or pause" },
  { actions: ["back", "ahead"], description: "The line 5 s back or ahead (like a click there)" },
  { actions: ["farBack", "farAhead"], description: "The line 30 s back or ahead" },
  { actions: ["hearReference", "hearTrackToAdd", "hearBoth"], description: "Hear the reference, the other release, both" },
  { actions: ["loop"], description: "Loop the marked stretch, or not" },
  { actions: ["minus1", "plus1"], description: "Offset −1 or +1 ms" },
  { actions: ["minus10", "plus10"], description: "Offset −10 or +10 ms" },
  { actions: ["minus100", "plus100"], description: "Offset −100 or +100 ms" },
];

export const AUDIO_SYNC_LINES: OverviewLine[] = AUDIO_SYNC_LEGEND.map(({ actions, description }) => ({
  keys: keysOf(AUDIO_SYNC_SHORTCUTS, actions),
  description,
}));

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
  {
    // D147, handled in use-audio-sync-keys.ts; also shown by "Keys" in the waveform dock.
    area: "Audio sync (not in text fields)",
    lines: AUDIO_SYNC_LINES,
  },
];
