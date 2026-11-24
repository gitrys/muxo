import { useCallback, useEffect, useState } from "react";
import { commands, type RuleSet_Serialize } from "@/bindings";
import { prefetchNamePreview } from "@/hooks/use-name-preview";
import { isChanged } from "@/lib/rule-draft";

/**
 * The rules for proposals (D26): the saved ones from the backend and the user's draft of them.
 * The draft lives here, above the views, so leaving the settings keeps unsaved changes. Saving
 * sends the whole draft; the backend checks it, stores it and makes every proposal again (the new
 * proposals arrive with `LibraryChanged`).
 */
export function useRules() {
  const [saved, setSaved] = useState<RuleSet_Serialize | null>(null);
  const [draft, setDraft] = useState<RuleSet_Serialize | null>(null);
  // The defaults, to reset single parts to; `null` until loaded (reset buttons stay hidden).
  const [defaults, setDefaults] = useState<RuleSet_Serialize | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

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

  const change = useCallback((update: (rules: RuleSet_Serialize) => RuleSet_Serialize) => {
    setDraft((current) => (current === null ? current : update(current)));
  }, []);

  const run = useCallback(async (action: () => ReturnType<typeof commands.rules>, failed: string) => {
    setBusy(true);
    setError(null);
    try {
      const result = await action();
      if (result.status === "ok") {
        setSaved(result.data);
        setDraft(result.data);
      } else {
        setError(result.error.message);
      }
    } catch (e: unknown) {
      setError(`${failed}: ${String(e)}`);
    } finally {
      setBusy(false);
    }
  }, []);

  const save = useCallback(async () => {
    if (draft !== null) await run(() => commands.setRules(draft), "Saving the rules failed");
  }, [draft, run]);

  const reset = useCallback(
    () => run(() => commands.resetRules(), "Resetting the rules failed"),
    [run],
  );

  const discard = useCallback(() => {
    setDraft(saved);
    setError(null);
  }, [saved]);

  return {
    draft,
    defaults,
    saved,
    changed: draft !== null && saved !== null && isChanged(draft, saved),
    error,
    busy,
    change,
    save,
    discard,
    reset,
  };
}
