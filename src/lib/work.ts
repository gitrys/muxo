import type { FileWork_Serialize, WorkView_Serialize } from "@/bindings";

/**
 * Where the files stand with remux and Quick-Edit, as the backend decides it (D83), made easy to
 * read: nothing here decides anything, it only looks things up in the backend's view.
 */
export type Work = {
  view: WorkView_Serialize;
  /** Where the file stands; `undefined` when there is nothing to tell. */
  of: (path: string) => FileWork_Serialize | undefined;
  /** Waits for or is in a remux or Quick-Edit: its tracks are locked (Inventar 3.10). */
  locked: (path: string) => boolean;
  /** Quick-Edit can write the file now (D28). */
  quickEditable: (path: string) => boolean;
};

export const EMPTY_WORK_VIEW: WorkView_Serialize = { files: [], ready: [], quickEditable: [], batch: null, writing: 0 };

/** True for a file that waits for or is in a remux or Quick-Edit. */
export function isLocked(work: FileWork_Serialize | undefined): boolean {
  return work?.state === "waiting" || work?.state === "running";
}

export function workFrom(view: WorkView_Serialize): Work {
  const byPath = new Map(view.files.map((file) => [file.path, file.work]));
  const quick = new Set(view.quickEditable);
  const of = (path: string) => byPath.get(path);
  return {
    view,
    of,
    locked: (path) => isLocked(of(path)),
    quickEditable: (path) => quick.has(path),
  };
}
