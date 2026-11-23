/**
 * The line at the bottom of the file list (D38): how many files there are, how many show, what is
 * selected and done. One line that is always there, so nothing in the list moves when it changes.
 */
export type ListCounts = {
  /** Files in the list. */
  total: number;
  /** Files shown after search, the quick filter and hiding done files. */
  shown: number;
  searching: boolean;
  /** A quick filter other than "All" is on (D41). */
  filtered: boolean;
  /** Files in the multi-selection (one file alone does not count as a selection). */
  selected: number;
  done: number;
  showDone: boolean;
};

function plural(n: number, one: string, many: string): string {
  return `${n} ${n === 1 ? one : many}`;
}

export function listStatus(c: ListCounts): string {
  const parts = [
    c.searching || c.filtered
      ? `${c.shown} of ${plural(c.total, "file", "files")}`
      : c.total === 0
        ? "No files"
        : plural(c.total, "file", "files"),
  ];
  if (c.selected > 1) parts.push(`${c.selected} selected`);
  if (c.done > 0) parts.push(`${c.done} done${c.showDone ? "" : " hidden"}`);
  return parts.join(" · ");
}
