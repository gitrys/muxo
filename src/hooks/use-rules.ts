import { useCallback, useEffect, useRef, useState } from "react";
import { commands, type RuleSet_Serialize } from "@/bindings";
import { prefetchNamePreview } from "@/hooks/use-name-preview";
import { isChanged } from "@/lib/rule-draft";
import { sameButSpaces } from "@/lib/same-but-spaces";
import { dismissToast, showToast } from "@/lib/toasts";

/** The pause after the last change before the rules are saved (W8, D207): saving makes every proposal again (D26). */
export const RULES_SAVE_DELAY_MS = 800;

type Outcome = Awaited<ReturnType<typeof commands.rules>>;

type Kept = { saved: RuleSet_Serialize | null; draft: RuleSet_Serialize | null; taken: RuleSet_Serialize | null };

function isUnsaved({ saved, draft, taken }: Kept): boolean {
  return draft !== null && saved !== null && draft !== taken && isChanged(draft, saved);
}

/**
 * The rules for proposals (D26): the saved ones from the backend and the user's draft of them.
 * The draft saves itself once the user pauses (W8, D207), and a toast offers to undo it; there is
 * no "Save" any more. A draft the backend refuses stays as it is, with the reason, until it is
 * fixed or its changes are undone. The draft lives here, above the views, so leaving the settings
 * keeps it; leaving them also saves what waits (`flush`).
 */
export function useRules() {
  const [saved, setSaved] = useState<RuleSet_Serialize | null>(null);
  const [draft, setDraft] = useState<RuleSet_Serialize | null>(null);
  // The defaults, to reset single parts to; `null` until loaded (reset buttons stay hidden).
  const [defaults, setDefaults] = useState<RuleSet_Serialize | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  // The draft as the backend took it, while it differs from the saved rules only by spaces at the
  // ends (`sameButSpaces`): it is saved, though it does not look the same.
  const [taken, setTaken] = useState<RuleSet_Serialize | null>(null);
  // The same values at once, for timers and answers that do not wait for a render.
  const latest = useRef<Kept>({ saved: null, draft: null, taken: null });
  const show = useCallback((part: Partial<Kept>) => {
    latest.current = { ...latest.current, ...part };
    setSaved(latest.current.saved);
    setDraft(latest.current.draft);
    setTaken(latest.current.taken);
  }, []);
  // Counts the changes of the draft: an answer replaces the draft only if none came meanwhile.
  const edits = useRef(0);
  // The commands run one after the other, so the newest rules are written last.
  const queue = useRef<Promise<unknown>>(Promise.resolve());
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const undoToast = useRef<number | null>(null);

  useEffect(() => {
    let active = true;
    commands
      .rules()
      .then((result) => {
        if (!active) return;
        if (result.status === "ok") {
          show({ saved: result.data, draft: result.data });
        } else {
          setError(result.error.message);
        }
      })
      .catch((e: unknown) => {
        if (active) setError(`The rules could not be loaded: ${String(e)}`);
      });
    commands
      .defaultRules()
      .then((result) => {
        if (active && result.status === "ok") setDefaults(result.data);
      })
      // Without defaults only the resets of single parts are missing; "Reset to defaults" works.
      .catch(() => {});
    return () => {
      active = false;
    };
  }, [show]);

  // The name preview of the saved rules, ahead of the page "Track names" (D54): at start, after
  // saving and after a reset.
  useEffect(() => {
    if (saved !== null) void prefetchNamePreview(saved.naming);
  }, [saved]);

  /**
   * Runs a command that answers with the rules as kept, after those sent before. The draft follows
   * only if the user did not change it since `at` (`edits`); else the newer draft waits for its own
   * save. Resolves to true on success.
   */
  const run = useCallback(
    async (action: () => Promise<Outcome>, failed: string, at: number): Promise<boolean> => {
      setBusy(true);
      setError(null);
      try {
        const result = await action();
        if (result.status === "ok") {
          const { draft: now } = latest.current;
          if (now !== null && edits.current !== at) show({ saved: result.data });
          else if (now !== null && sameButSpaces(now, result.data)) show({ saved: result.data, taken: now });
          else show({ saved: result.data, draft: result.data, taken: null });
          return true;
        }
        setError(result.error.message);
      } catch (e: unknown) {
        setError(`${failed}: ${String(e)}`);
      } finally {
        setBusy(false);
      }
      return false;
    },
    [show],
  );
  const queued = useCallback(<T,>(work: () => Promise<T>): Promise<T> => {
    // `run` never rejects, so one that failed does not stop the next.
    const next = queue.current.then(work);
    queue.current = next;
    return next;
  }, []);

  const clearTimer = () => {
    if (timer.current !== null) clearTimeout(timer.current);
    timer.current = null;
  };

  /**
   * Saves the draft if it differs from the saved rules, and offers to undo it. It is looked at once
   * its turn comes: a change taken back while the one before was being saved is a change again.
   */
  const save = useCallback((): Promise<void> => {
    clearTimer();
    return queued(async () => {
      const { draft: sent, saved: before } = latest.current;
      if (sent === null || before === null || !isUnsaved(latest.current)) return;
      if (!(await run(() => commands.setRules(sent), "Saving the rules failed", edits.current))) return;
      if (undoToast.current !== null) dismissToast(undoToast.current);
      undoToast.current = showToast("Rules saved. Every file got new proposals.", "info", {
        label: "Undo",
        run: () => {
          undoToast.current = null;
          clearTimer();
          const at = ++edits.current;
          show({ draft: before, taken: null });
          void queued(() => run(() => commands.setRules(before), "Undoing the rules failed", at));
        },
      });
    });
  }, [queued, run, show]);

  const change = useCallback(
    (update: (rules: RuleSet_Serialize) => RuleSet_Serialize) => {
      const { draft: current } = latest.current;
      if (current !== null) {
        edits.current += 1;
        show({ draft: update(current) });
      }
      clearTimer();
      timer.current = setTimeout(() => void save(), RULES_SAVE_DELAY_MS);
    },
    [save, show],
  );

  // A change that waits when the hook goes (the window closes) cannot be sent any more; the timer goes.
  useEffect(() => clearTimer, []);

  /** Everything back to the defaults: also the draft, changed or refused, which else came back with the next save. */
  const reset = useCallback((): Promise<void> => {
    clearTimer();
    const at = ++edits.current;
    return queued(() => run(() => commands.resetRules(), "Resetting the rules failed", at)).then(() => undefined);
  }, [queued, run]);

  /** Takes back the changes the backend refused: the draft is the saved rules again. */
  const discard = useCallback(() => {
    clearTimer();
    edits.current += 1;
    show({ draft: latest.current.saved, taken: null });
    setError(null);
  }, [show]);

  /** Saves now what waits, e.g. when the settings are left (W8); then the draft shows what was kept. */
  const flush = useCallback(async () => {
    await save();
    const { saved: kept, draft: now, taken: same } = latest.current;
    if (now !== null && now === same) show({ draft: kept, taken: null });
  }, [save, show]);

  return {
    draft,
    defaults,
    saved,
    changed: isUnsaved({ saved, draft, taken }),
    error,
    busy,
    change,
    flush,
    discard,
    reset,
  };
}
