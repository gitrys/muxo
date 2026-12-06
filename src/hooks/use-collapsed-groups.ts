import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { commands, type GroupList } from "@/bindings";
import { keptCollapsed, type FileGroups } from "@/lib/file-groups";
import { showToast } from "@/lib/toasts";
import { useBackendValue } from "./use-backend-value";

const NONE: ReadonlySet<string> = new Set();

/** What a failed read or save names. */
const LIST_NAME: Record<GroupList, string> = {
  files: "The collapsed sections of the file list",
  onlineSubtitles: "The collapsed sections of the Online subtitles list",
  subtitles: "The collapsed sections of the Subtitles tab",
};

/**
 * The collapsed sections of `list`, kept by the backend across starts (D160); each grouped list
 * has its own (D160 addendum). A click
 * shows at once; the sets are saved one after the other, so quick clicks keep their order. Only
 * ids of sections that exist among all files are saved, so ids of removed series drop out. If
 * reading or saving fails, a warning says so and the list works on for this run.
 */
export function useCollapsedGroups(list: GroupList) {
  const read = useCallback(() => commands.collapsedGroups(list), [list]);
  const stored = useBackendValue(read, LIST_NAME[list]);
  const [shown, setShown] = useState<ReadonlySet<string> | null>(null);
  const saving = useRef<Promise<void>>(Promise.resolve());
  const { save, error, value } = stored;

  useEffect(() => {
    if (error !== null) showToast(error, "warning");
  }, [error]);

  const kept = useMemo(() => (value === null ? null : new Set(value)), [value]);

  /** `extra`: sections of the list besides movies, series and seasons (see `keptCollapsed`). */
  const set = (next: ReadonlySet<string>, all: FileGroups, extra: readonly string[] = []) => {
    setShown(next);
    const ids = keptCollapsed(next, all, extra);
    saving.current = saving.current.then(async () => {
      await save(() => commands.setCollapsedGroups(list, ids));
    });
  };

  return {
    collapsed: shown ?? kept ?? NONE,
    /** False until the saved state is read (or could not be read), so nothing springs open and shut. */
    ready: shown !== null || value !== null || error !== null,
    set,
  };
}
