import { useEffect, useMemo, useRef, useState } from "react";
import { commands } from "@/bindings";
import { keptCollapsed, type FileGroups } from "@/lib/file-groups";
import { showToast } from "@/lib/toasts";
import { useBackendValue } from "./use-backend-value";

const NONE: ReadonlySet<string> = new Set();

/**
 * The collapsed sections of the file list, kept by the backend across starts (D160). A click
 * shows at once; the sets are saved one after the other, so quick clicks keep their order. Only
 * ids of sections that exist among all files are saved, so ids of removed series drop out. If
 * reading or saving fails, a warning says so and the list works on for this run.
 */
export function useCollapsedGroups() {
  const stored = useBackendValue(commands.collapsedGroups, "The collapsed sections of the file list");
  const [shown, setShown] = useState<ReadonlySet<string> | null>(null);
  const saving = useRef<Promise<void>>(Promise.resolve());
  const { save, error, value } = stored;

  useEffect(() => {
    if (error !== null) showToast(error, "warning");
  }, [error]);

  const read = useMemo(() => (value === null ? null : new Set(value)), [value]);

  const set = (next: ReadonlySet<string>, all: FileGroups) => {
    setShown(next);
    const ids = keptCollapsed(next, all);
    saving.current = saving.current.then(async () => {
      await save(() => commands.setCollapsedGroups(ids));
    });
  };

  return {
    collapsed: shown ?? read ?? NONE,
    /** False until the saved state is read (or could not be read), so nothing springs open and shut. */
    ready: shown !== null || value !== null || error !== null,
    set,
  };
}
