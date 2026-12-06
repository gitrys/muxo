/**
 * Subtitles in the folder sidebar (D44): the chips their names give and the files they can go to.
 * Taken over from MKV Track Worker (`folder-sidebar/entry-display.ts`, the context menu).
 */
import type { SubtitleTags } from "@/bindings";

/** More chips would crowd the name; the rest goes into the tooltip. */
export const MAX_CHIPS = 3;

/** "EN", "forced", "HI", "comm." from the tags of a subtitle name. */
export function subtitleChips(tags: SubtitleTags | null | undefined): { shown: string[]; hidden: string[] } {
  if (!tags) return { shown: [], hidden: [] };
  const chips: string[] = [];
  if (tags.language) chips.push(tags.language.toUpperCase());
  if (tags.forced) chips.push("forced");
  if (tags.hearingImpaired) chips.push("HI");
  if (tags.commentary) chips.push("comm.");
  return { shown: chips.slice(0, MAX_CHIPS), hidden: chips.slice(MAX_CHIPS) };
}

/** A file of the list as the sidebar offers it for subtitles. */
export type SubtitleTarget = { path: string; name: string; locked: boolean };

/** The files for "Add to file ▸": the suggested one first, the rest in list order. */
export function orderedTargets(files: SubtitleTarget[], suggested: string | undefined): SubtitleTarget[] {
  const first = files.find((file) => file.path === suggested);
  return first ? [first, ...files.filter((file) => file !== first)] : files;
}

/**
 * Why subtitles cannot go to the open file, or null when they can. `open` is the path of the file
 * shown in the details (null with none or several selected).
 */
export function openFileProblem(open: string | null, files: SubtitleTarget[]): string | null {
  const file = open === null ? undefined : files.find((item) => item.path === open);
  if (!file) return "Open a file in the list first: subtitles go to the file shown on the right.";
  if (file.locked) return `${file.name} waits for or is in a remux, Quick-Edit or audio merge. Add subtitles when it is done.`;
  return null;
}
