import type { TrackProposal_Serialize } from "@/bindings";

/** How long the frame marks what a link opened, before it fades (D54 addendum). */
export const LINKED_MS = 2000;

/**
 * The frame around what a link opened: a settings section, or the track row the user comes back
 * to. Only while `data-linked` is set (`markLinked`); it fades with the transition.
 */
export const LINKED_FRAME =
  "motion-safe:transition-shadow motion-safe:duration-700 data-[linked]:ring-2 data-[linked]:ring-primary";

/** Whether link targets are framed (setting "Highlight link targets", D80); on until read. */
let framesOn = true;

/** Switches the frame of link targets on or off, as the appearance setting says. */
export function setLinkFrames(on: boolean) {
  framesOn = on;
}

/** Frames `element` for `LINKED_MS`, so the eye finds what a link opened; not if switched off. */
export function markLinked(element: HTMLElement) {
  if (!framesOn) return;
  element.setAttribute("data-linked", "");
  window.setTimeout(() => element.removeAttribute("data-linked"), LINKED_MS);
}

/** How long a section opened by a link stays at the top while its page still builds (D54). */
const SETTLE_MS = 1000;

/** What the user does to take over the scrolling; any of them ends `keepAtTop`. */
const USER_INPUT = ["wheel", "touchstart", "keydown", "pointerdown"] as const;

/**
 * Scrolls `section` to the top, frames it, and keeps it there for a moment: a part of the page
 * above it that loads later (e.g. a preview) would push it down otherwise. Ends after `SETTLE_MS`
 * or as soon as the user scrolls, types or clicks.
 */
export function keepAtTop(section: HTMLElement) {
  const scroll = () => section.scrollIntoView({ block: "start" });
  scroll();
  markLinked(section);
  const page = section.parentElement;
  if (!page || typeof ResizeObserver === "undefined") return;
  const observer = new ResizeObserver(scroll);
  observer.observe(page);
  const stop = () => {
    observer.disconnect();
    clearTimeout(timer);
    for (const type of USER_INPUT) window.removeEventListener(type, stop, true);
  };
  const timer = setTimeout(stop, SETTLE_MS);
  for (const type of USER_INPUT) window.addEventListener(type, stop, { capture: true, passive: true });
}

/**
 * Where a link at a track came from: the track of a file, to go back to (D54 addendum). Going back
 * shows it only while the file is still listed (`goTo` in App.tsx, D80).
 */
export type ReturnPoint = { path: string; name: string; trackId: number };

/**
 * A track the track table shows when it starts: scrolled into view and framed for a moment. Its
 * row opens only on the way back to where a link was followed (`openRow`, D54 addendum: the user
 * came from that open row); "Show in Main" only shows the track.
 */
export type TrackReveal = { trackId: number; openRow: boolean };

/**
 * How the track table starts with `reveal`: its row open if asked for, and the group of removed
 * tracks open if the track is in it, else it could not be seen (`null`: as the setting says).
 */
export function revealedStart(
  reveal: TrackReveal | null,
  tracks: readonly TrackProposal_Serialize[],
): { open: number[]; removedHidden: boolean | null } {
  const track = reveal === null ? undefined : tracks.find((t) => t.id === reveal.trackId);
  if (!reveal || !track) return { open: [], removedHidden: null };
  return { open: reveal.openRow ? [track.id] : [], removedHidden: track.keep ? null : false };
}
