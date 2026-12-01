import { commands, type HiRules_Serialize } from "@/bindings";
import { useBackendValue } from "./use-backend-value";

/**
 * Settings › Subtitle files (D66): what the HI removal removes, saved on each change. The default
 * rules come from the backend, for "Reset"; a failed read of either is shown (audit rules 2–15,
 * point 5). Where subtitles are saved is no setting any more: exports ask, adding keeps only
 * Muxo's copy (D96).
 */
export function useSubtitleFiles() {
  const rules = useBackendValue(commands.hiRules, "The HI rules");
  const defaults = useBackendValue(commands.defaultHiRules, "The default HI rules");
  return {
    rules: rules.value,
    defaults: defaults.value,
    error: rules.error ?? defaults.error,
    busy: rules.busy,
    setRules: (next: HiRules_Serialize) => rules.save(() => commands.setHiRules(next)),
    /** Reads the rules again, changed elsewhere meanwhile (the Subtitles tab stays loaded, D108). */
    reload: () => rules.reload(),
  };
}
