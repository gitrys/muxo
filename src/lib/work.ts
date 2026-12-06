import type { FileActions_Serialize, FileWork_Serialize, WorkView_Serialize } from "@/bindings";

/**
 * What runs and where the files stand, as the backend decides it (D83, D84), made easy to read:
 * nothing here decides anything, it only looks things up in the backend's view.
 */
export type Work = {
  view: WorkView_Serialize;
  /** Where the file stands; `undefined` when there is nothing to tell. */
  of: (path: string) => FileWork_Serialize | undefined;
  /** What the listed file allows now; `undefined` for a file that is not listed. */
  actions: (path: string) => FileActions_Serialize | undefined;
  /** Waits for or is in a remux, Quick-Edit or audio merge: its tracks are locked (Inventar 3.10). */
  locked: (path: string) => boolean;
  /** Quick-Edit can write the file now (D28). */
  quickEditable: (path: string) => boolean;
};

export const EMPTY_WORK_VIEW: WorkView_Serialize = {
  files: [],
  actions: [],
  ready: [],
  batch: null,
  writing: 0,
  activities: [],
  analysing: false,
  analysisStopped: null,
  pending: 0,
  tmdbStopped: null,
  toolJobs: [],
};

/** True for a file that waits for or is in a remux, Quick-Edit or audio merge. */
export function isLocked(work: FileWork_Serialize | undefined): boolean {
  return work?.state === "waiting" || work?.state === "running";
}

export function workFrom(view: WorkView_Serialize): Work {
  const byPath = new Map(view.files.map((file) => [file.path, file.work]));
  const actionsByPath = new Map(view.actions.map((entry) => [entry.path, entry.actions]));
  const of = (path: string) => byPath.get(path);
  const actions = (path: string) => actionsByPath.get(path);
  return {
    view,
    of,
    actions,
    locked: (path) => isLocked(of(path)),
    quickEditable: (path) => {
      const allowed = actions(path);
      return allowed !== undefined && allowed.quickEdit === null;
    },
  };
}
