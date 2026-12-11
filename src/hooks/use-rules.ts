import { useCallback, useEffect, useRef, useState } from "react";
import { commands, type RuleSet_Serialize } from "@/bindings";
import { prefetchNamePreview } from "@/hooks/use-name-preview";
import { isChanged } from "@/lib/rule-draft";
import { dismissToast, showToast } from "@/lib/toasts";

/** The pause after the last change before the rules are saved (W8, D207): saving makes every proposal again (D26). */
export const RULES_SAVE_DELAY_MS = 800;

type Outcome = Awaited<ReturnType<typeof commands.rules>>;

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
  // The latest values for timers and callbacks that outlive a render.
  const latest = useRef({ saved, draft });
  useEffect(() => {
    latest.current = { saved, draft };
  }, [saved, draft]);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const undoToast = useRef<number | null>(null);

  useEffect(() => {
    let active = true;
    commands
      .rules()
      .then((result) => {
        if (!active) return;
        if (result.status === "ok") {
          setSaved(result.data);
          setDraft(result.data);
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
  }, []);

  // The name preview of the saved rules, ahead of the page "Track names" (D54): at start, after
  // saving and after a reset.
  useEffect(() => {
    if (saved !== null) void prefetchNamePreview(saved.naming);
  }, [saved]);

  /**
   * Runs a command that answers with the rules as kept. The draft follows only if the user did not
   * change it meanwhile; else the newer draft waits for its own save. Resolves to true on success.
   */
  const run = useCallback(
    async (action: () => Promise<Outcome>, failed: string, sent: RuleSet_Serialize | null): Promise<boolean> => {
      setBusy(true);
      setError(null);
      try {
        const result = await action();
        if (result.status === "ok") {
          setSaved(result.data);
          setDraft((current) => (current === null || current === sent ? result.data : current));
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
    [],
  );

  const clearTimer = () => {
    if (timer.current !== null) clearTimeout(timer.current);
    timer.current = null;
  };

  /** Saves the draft now if it differs from the saved rules, and offers to undo it. */
  const save = useCallback(async () => {
    clearTimer();
    const { draft: sent, saved: before } = latest.current;
    if (sent === null || before === null || !isChanged(sent, before)) return;
    if (!(await run(() => commands.setRules(sent), "Saving the rules failed", sent))) return;
    if (undoToast.current !== null) dismissToast(undoToast.current);
    undoToast.current = showToast("Rules saved. Every file got new proposals.", "info", {
      label: "Undo",
      run: () => {
        undoToast.current = null;
        clearTimer();
        setDraft(before);
        void run(() => commands.setRules(before), "Undoing the rules failed", before);
      },
    });
  }, [run]);

  const change = useCallback(
    (update: (rules: RuleSet_Serialize) => RuleSet_Serialize) => {
      setDraft((current) => (current === null ? current : update(current)));
      clearTimer();
      timer.current = setTimeout(() => void save(), RULES_SAVE_DELAY_MS);
    },
    [save],
  );

  // A change that waits when the hook goes (the window closes) cannot be sent any more; the timer goes.
  useEffect(() => clearTimer, []);

  const reset = useCallback(() => {
    clearTimer();
    return run(() => commands.resetRules(), "Resetting the rules failed", null).then(() => undefined);
  }, [run]);

  /** Takes back the changes the backend refused: the draft is the saved rules again. */
  const discard = useCallback(() => {
    clearTimer();
    setDraft(latest.current.saved);
    setError(null);
  }, []);

  return {
    draft,
    defaults,
    saved,
    changed: draft !== null && saved !== null && isChanged(draft, saved),
    error,
    busy,
    change,
    /** Saves now what waits, e.g. when the settings are left (W8). */
    flush: save,
    discard,
    reset,
  };
}
