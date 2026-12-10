import type { QuickEditBlocker, RemuxStarted } from "@/bindings";

/** One sentence about what starting the remux did. */
export function describeRemuxStarted(result: RemuxStarted): string {
  const parts: string[] = [];
  if (result.queued > 0) {
    parts.push(`Remuxing ${result.queued} ${result.queued === 1 ? "file" : "files"}.`);
  }
  if (result.skipped.length > 0) {
    const list = result.skipped.map((s) => `${s.name} (${s.reason})`).join("; ");
    parts.push(`${result.skipped.length} skipped: ${list}.`);
  }
  return parts.length === 0 ? "No file is ready to remux." : parts.join(" ");
}

/** One sentence about what starting Quick-Edit did. */
export function describeQuickEditStarted(result: RemuxStarted): string {
  const parts: string[] = [];
  if (result.queued > 0) {
    parts.push(`Editing ${result.queued} ${result.queued === 1 ? "file" : "files"} in place.`);
  }
  if (result.skipped.length > 0) {
    const list = result.skipped.map((s) => `${s.name} (${s.reason})`).join("; ");
    parts.push(`${result.skipped.length} skipped: ${list}.`);
  }
  return parts.length === 0 ? "No file can be edited in place." : parts.join(" ");
}

/** Why Quick-Edit cannot write the proposal, for the button's explanation. */
export const QUICK_EDIT_BLOCKER_TEXT: Record<QuickEditBlocker, string> = {
  external: "Subtitle files are added, which needs a remux.",
  removed: "Tracks are removed, which needs a remux.",
  moved: "Tracks are reordered, which needs a remux.",
  nothing: "Nothing to change: the file already has these values.",
};

/**
 * Where the dialog for the output folder starts (ta_01 point 7, #8): in the output folder chosen
 * so far, else in the folder of the file at hand; `undefined` leaves it to the system.
 */
export function outputDirDialogStart(outputDir: string | null, nearFile: string | null): string | undefined {
  if (outputDir !== null && outputDir !== "") return outputDir;
  if (nearFile === null) return undefined;
  const cut = Math.max(nearFile.lastIndexOf("/"), nearFile.lastIndexOf("\\"));
  if (cut <= 0) return undefined;
  // "C:\film.mkv" lies in "C:\", not in "C:".
  return nearFile.slice(0, cut).endsWith(":") ? nearFile.slice(0, cut + 1) : nearFile.slice(0, cut);
}

/**
 * What the remux button at the bottom takes (D125, D126): the selected files, a shown series or
 * season, or all ready files ("all" while one file is open, which has its own Remux, ta_01).
 */
export type RemuxScope = "selected" | "season" | "series" | "all" | "ready";

/** The words on the remux button at the bottom. */
export function remuxButtonText(count: number, scope: RemuxScope): string {
  if (count === 0) return "Nothing to remux";
  switch (scope) {
    case "selected":
      return `Remux ${count} selected`;
    case "season":
      return `Remux ${count} in season`;
    case "series":
      return `Remux ${count} in series`;
    case "all":
      return `Remux all ${count} ready`;
    case "ready":
      return `Remux ${count} ready`;
  }
}
