/**
 * Messages that name files, e.g. "38 skipped: a.mkv (not analysed yet); …" (D223). With a large
 * selection the whole list made a toast taller than the window. A message therefore exists twice:
 * `text` names the first few and counts the rest, `full` names all and is what "Copy" copies.
 */

/** How many a message names before "and N more". */
export const NAMED_AT_MOST = 3;

export type ShortMessage = { text: string; full: string };

/** Puts the entries of a list into one sentence. */
export type ListJoin = (entries: readonly string[]) => string;

export const joinAll: ListJoin = (entries) => entries.join("; ");

const joinShort: ListJoin = (entries) =>
  entries.length <= NAMED_AT_MOST
    ? joinAll(entries)
    : `${joinAll(entries.slice(0, NAMED_AT_MOST))}; and ${entries.length - NAMED_AT_MOST} more`;

/** The message `describe` words, with its lists cut short and in full. */
export function shortMessage(describe: (join: ListJoin) => string): ShortMessage {
  return { text: describe(joinShort), full: describe(joinAll) };
}
