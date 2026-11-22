import { commands, type Exclusions } from "@/bindings";
import { useBackendValue } from "./use-backend-value";

/**
 * What the folder search leaves out (D31): the saved lists, the defaults for Reset, and saving.
 * Each change is saved at once; the backend returns the lists as kept (trimmed, no repeats).
 */
export function useExclusions() {
  const saved = useBackendValue(commands.exclusions, "The exclusions");
  const defaults = useBackendValue(commands.defaultExclusions, "The default exclusions");
  return {
    saved: saved.value,
    defaults: defaults.value,
    error: saved.error ?? defaults.error,
    busy: saved.busy,
    save: (exclusions: Exclusions) => saved.save(() => commands.setExclusions(exclusions)),
  };
}
