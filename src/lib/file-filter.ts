/**
 * The quick filters of the file list (D41), as in the old app (`main-queue.tsx`, `queue-model.ts`):
 * All, Review, Ready, In place. They only change what the list shows, never what gets remuxed.
 */
import type { Job_Serialize, LibraryFile_Serialize } from "@/bindings";
import { isDone, needsReview, quickEditable } from "@/lib/remux-jobs";

export type FileFilter = "all" | "review" | "ready" | "inplace";

export const FILE_FILTERS: Array<{ id: FileFilter; label: string; title?: string }> = [
  { id: "all", label: "All" },
  {
    id: "review",
    label: "Review",
    title: "Files with a kept track without a language or an uncertain TMDB match",
  },
  { id: "ready", label: "Ready", title: "Analysed, not done and nothing to review" },
  {
    id: "inplace",
    label: "In place",
    title: "Files “Edit in place” can write without a remux: only names, languages or flags change",
  },
];

/** Whether `file` shows under `filter`; `jobs` are the newest remux or Quick-Edit job per file. */
export function matchesFilter(
  file: LibraryFile_Serialize,
  filter: FileFilter,
  jobs: Map<string, Job_Serialize>,
): boolean {
  switch (filter) {
    case "all":
      return true;
    case "review":
      return needsReview(file);
    case "ready":
      return file.status.status === "ready" && !needsReview(file) && !isDone(file, jobs.get(file.path));
    case "inplace":
      return quickEditable([file], jobs).length === 1;
  }
}

/** How many of `files` each chip would show (after search and hiding done files, before the chip). */
export function filterCounts(files: LibraryFile_Serialize[], jobs: Map<string, Job_Serialize>): Record<FileFilter, number> {
  const counts: Record<FileFilter, number> = { all: 0, review: 0, ready: 0, inplace: 0 };
  for (const file of files) {
    for (const { id } of FILE_FILTERS) {
      if (matchesFilter(file, id, jobs)) counts[id] += 1;
    }
  }
  return counts;
}
