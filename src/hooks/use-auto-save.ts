import { useEffect, useRef, useState, type Dispatch, type SetStateAction } from "react";
import { dismissToast, showToast } from "@/lib/toasts";

/** The pause after the last change before a settings page saves (W8, D207). */
export const AUTO_SAVE_DELAY_MS = 800;

const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);

/** A draft for `useAutoSave`, made before it: `null` while nothing is changed. */
export function useDraft<T>() {
  return useState<T | null>(null);
}

/**
 * A settings value the user changes in a draft that saves itself after a pause, with Undo in a
 * toast (W8, D207), so no page has a "Save" and leaving it loses nothing: what still waits is
 * saved when the page goes. `ready` holds the save back while the draft is known to be wrong
 * (e.g. a template mid-typing); the backend checks it again anyway. `save` resolves to true when
 * the backend took it; a refusal leaves the draft and its message where the page shows errors.
 */
export function useAutoSave<T>({
  saved,
  save,
  ready = true,
  what,
  draft: [draft, setDraft],
}: {
  saved: T | null;
  save: (value: T) => Promise<boolean>;
  ready?: boolean;
  /** Names it in the toast: "File names saved." */
  what: string;
  /** The draft from `useDraft`, made by the page so a preview of it can decide `ready`. */
  draft: [T | null, Dispatch<SetStateAction<T | null>>];
}) {
  const shown = draft ?? saved;
  const changed = draft !== null && saved !== null && !same(draft, saved);
  const undoToast = useRef<number | null>(null);
  // The latest values for the save when the page goes.
  const latest = useRef({ draft, saved, changed, ready, save });
  useEffect(() => {
    latest.current = { draft, saved, changed, ready, save };
  });

  const key = draft === null ? null : JSON.stringify(draft);
  useEffect(() => {
    if (!changed || !ready || draft === null || saved === null) return;
    const before = saved;
    const sent = draft;
    const timer = setTimeout(() => {
      void save(sent).then((took) => {
        if (!took) return;
        setDraft((current) => (current !== null && same(current, sent) ? null : current));
        if (undoToast.current !== null) dismissToast(undoToast.current);
        undoToast.current = showToast(`${what} saved.`, "info", {
          label: "Undo",
          run: () => {
            undoToast.current = null;
            setDraft(null);
            void save(before);
          },
        });
      });
    }, AUTO_SAVE_DELAY_MS);
    return () => clearTimeout(timer);
    // `key` stands for the draft: a new object with the same values does not start the pause again.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key, changed, ready]);

  // The page goes (another page, another tab): what waits is saved now.
  useEffect(
    () => () => {
      const { draft: waiting, changed: pending, ready: fine, save: write } = latest.current;
      if (pending && fine && waiting !== null) void write(waiting);
    },
    [],
  );

  return {
    /** The draft, or the saved value while nothing is changed; `null` until loaded. */
    shown,
    changed,
    set: (next: T) => setDraft(next),
    /** Takes back the changes not saved (after a refusal). */
    discard: () => setDraft(null),
  };
}
