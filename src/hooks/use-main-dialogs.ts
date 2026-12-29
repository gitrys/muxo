import { useState } from "react";
import { type Season } from "@/lib/season-subtitles";

/** The dialogs of Main (D28, D52, D60, D62, D68, D90, D118): what each is open for; none is open with `null`. */
export function useMainDialogs() {
  /** Syncing an added subtitle (D68). */
  const [syncFor, setSyncFor] = useState<{ path: string; trackId: number } | null>(null);
  /** The file whose mkvmerge command is shown (dry run, D90). */
  const [commandFor, setCommandFor] = useState<string | null>(null);
  /** Subtitles for the episodes of a season, assigned in a dialog (D60). */
  const [seasonAdd, setSeasonAdd] = useState<{ season: Season; subtitles: string[] } | null>(null);
  /** The file whose changes go to files with the same tracks (D62). */
  const [applyFrom, setApplyFrom] = useState<string | null>(null);
  /** The files whose removal from the list waits to be confirmed (D118). */
  const [removeFilesFor, setRemoveFilesFor] = useState<string[] | null>(null);
  /** The files the menu's "Original language…" is for (D52). */
  const [languageFor, setLanguageFor] = useState<string[] | null>(null);
  /** The files "Edit in place" from the menu waits to be confirmed for (D28, D52). */
  const [quickEditFor, setQuickEditFor] = useState<string[] | null>(null);
  return {
    syncFor,
    setSyncFor,
    commandFor,
    setCommandFor,
    seasonAdd,
    setSeasonAdd,
    applyFrom,
    setApplyFrom,
    removeFilesFor,
    setRemoveFilesFor,
    languageFor,
    setLanguageFor,
    quickEditFor,
    setQuickEditFor,
  };
}

export type MainDialogsState = ReturnType<typeof useMainDialogs>;
