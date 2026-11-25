import { useRef, useState } from "react";
import { commands } from "@/bindings";
import { useBackendValue } from "./use-backend-value";

/**
 * The profiles folded in Settings › Profiles, by name, kept by the backend across starts. A fold
 * shows at once; the lists are saved one after the other, so quick clicks keep their order. If a
 * save fails, the last saved list shows again with the message.
 */
export function useCollapsedProfiles() {
  const stored = useBackendValue(commands.collapsedProfiles, "The folded profiles");
  const [shown, setShown] = useState<string[] | null>(null);
  const saving = useRef<Promise<void>>(Promise.resolve());
  const { save } = stored;
  const set = (names: string[]) => {
    setShown(names);
    saving.current = saving.current.then(async () => {
      if (!(await save(() => commands.setCollapsedProfiles(names)))) setShown(null);
    });
  };
  return {
    /** `null` until read (or if it cannot be read: see `error`). */
    folded: shown ?? stored.value,
    error: stored.error,
    set,
  };
}
