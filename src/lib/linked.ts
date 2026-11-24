import type { TrackProposal_Serialize } from "@/bindings";

/** How long the frame marks what a link opened, before it fades (D54 addendum). */
export const LINKED_MS = 2000;

/**
 * The frame around what a link opened: a settings section, or the track row the user comes back
 * to. Only while `data-linked` is set (`markLinked`); it fades with the transition.
 */
export const LINKED_FRAME =
  "motion-safe:transition-shadow motion-safe:duration-700 data-[linked]:ring-2 data-[linked]:ring-primary";

/** Frames `element` for `LINKED_MS`, so the eye finds what a link opened. */
export function markLinked(element: HTMLElement) {
  element.setAttribute("data-linked", "");
  window.setTimeout(() => element.removeAttribute("data-linked"), LINKED_MS);
}

/** Where a link into the settings came from: the track of a file, to go back to (D54 addendum). */
export type ReturnPoint = { path: string; name: string; trackId: number };

/** The file to go back to, if it is still in the list; else going back only shows Main. */
export function returnPath(point: ReturnPoint | null, paths: readonly string[]): string | null {
  return point !== null && paths.includes(point.path) ? point.path : null;
}

/**
 * How the track table starts when the user comes back to `trackId`: that row open, and the group
 * of removed tracks open if the track is in it (`null`: as the setting says).
 */
export function revealedStart(
  trackId: number | null,
  tracks: readonly TrackProposal_Serialize[],
): { open: number[]; removedHidden: boolean | null } {
  const track = trackId === null ? undefined : tracks.find((t) => t.id === trackId);
  if (!track) return { open: [], removedHidden: null };
  return { open: [track.id], removedHidden: track.keep ? null : false };
}
