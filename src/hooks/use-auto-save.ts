import { useEffect, useRef, useState, type Dispatch, type SetStateAction } from "react";
import { sameButSpaces } from "@/lib/same-but-spaces";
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
  // The draft as `save` took it. It stays shown while the saved value differs only by spaces at the
  // ends (`sameButSpaces`), so a pause while typing does not take the space before the next word.
  const [taken, setTaken] = useState<T | null>(null);
  const done = draft !== null && taken !== null && same(draft, taken);
  const shown = draft !== null && (!done || sameButSpaces(draft, saved)) ? draft : saved;
  const changed = draft !== null && saved !== null && !done && !same(draft, saved);
  const undoToast = useRef<number | null>(null);
  // The latest values for the save when the page goes.
  const latest = useRef({ draft, changed, ready, save });
  useEffect(() => {
    latest.current = { draft, changed, ready, save };
  });
  // What the backend has, also before the next render; what "Undo" brings back.
  const kept = useRef(saved);
  useEffect(() => {
    kept.current = saved;
  }, [saved]);
  // The value on its way to the backend, and the last save sent. The saves run one after the
  // other, so the newest value is written last.
  const sending = useRef<T | null>(null);
  const last = useRef<Promise<unknown> | null>(null);
  /** Saves `value` after the saves before it; answers whether it was taken and what it replaced. */
  const write = (value: T): Promise<{ took: boolean; before: T | null }> => {
    const send = async () => {
      const before = kept.current;
      const took = await latest.current.save(value);
      if (took) kept.current = value;
      return { took, before };
    };
    sending.current = value;
    const next = (last.current === null ? send() : last.current.then(send)).finally(() => {
      if (last.current !== next) return;
      last.current = null;
      sending.current = null;
    });
    last.current = next;
    return next;
  };

  const key = draft === null ? null : JSON.stringify(draft);
  useEffect(() => {
    if (!changed || !ready || draft === null) return;
    const sent = draft;
    const timer = setTimeout(() => {
      void write(sent).then(({ took, before }) => {
        if (!took) return;
        setTaken(sent);
        if (undoToast.current !== null) dismissToast(undoToast.current);
        undoToast.current = showToast(`${what} saved.`, "info", {
          label: "Undo",
          run: () => {
            undoToast.current = null;
            setDraft(null);
            if (before !== null) void write(before);
          },
        });
      });
    }, AUTO_SAVE_DELAY_MS);
    return () => clearTimeout(timer);
    // `key` stands for the draft: a new object with the same values does not start the pause again.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key, changed, ready]);

  // The page goes (another page, another tab): what waits is saved now, also a change taken back
  // while it was on its way.
  useEffect(
    () => () => {
      const { draft: waiting, changed: pending, ready: fine } = latest.current;
      if (waiting === null || !fine) return;
      if (sending.current === null ? pending : !same(waiting, sending.current)) void write(waiting);
    },
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [],
  );

  return {
    /** The draft, or the saved value while nothing is changed; `null` until loaded. */
    shown,
    changed,
    set: (next: T) => {
      setTaken(null);
      setDraft(next);
    },
    /** Takes back the changes not saved (after a refusal). */
    discard: () => setDraft(null),
  };
}
