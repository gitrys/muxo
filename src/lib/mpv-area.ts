import type { PinArea } from "@/bindings";

/**
 * Where mpv shows in the editor (D109): what the page tells the backend about its place. Pure, so
 * it can be tested; the component measures and calls it every frame.
 */

/** A box on the page, in CSS pixels (a `DOMRect` fits). */
export type Box = { left: number; top: number; right: number; bottom: number; width: number; height: number };

/** The place cannot be seen now (another tab, the list, scrolled away): mpv hides and pauses. */
export const HIDDEN: PinArea = { x: 0, y: 0, width: 0, height: 0, covered: false };

/**
 * What of Muxo's page floats and could lie over the place: dropdowns, popovers and menus (Radix),
 * and the messages at the bottom right. The child window of mpv would hide them.
 */
export const FLOATING = "[data-radix-popper-content-wrapper], div[aria-live='polite'] > [role='status']";
/** An open dialog dims the whole window: it covers the place wherever it is. */
export const DIALOG = "[data-slot='dialog-overlay']";

export function overlaps(a: Box, b: Box): boolean {
  return a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom;
}

/**
 * The place `box` as the backend wants it: in physical pixels of the window's inside (`scale` is
 * `devicePixelRatio`, which has the zoom in it), hidden unless the tab `view` shows all of it (a
 * pixel of slack), and `covered` while a floating part of the page (`layers`) or a dialog lies
 * over it: mpv steps aside then and goes on.
 */
export function placeOf(box: Box, view: Box, layers: Box[], dialogOpen: boolean, scale: number): PinArea {
  const shown =
    box.width > 0 &&
    box.height > 0 &&
    box.top >= view.top - 1 &&
    box.bottom <= view.bottom + 1 &&
    box.left >= view.left - 1 &&
    box.right <= view.right + 1;
  if (!shown) return HIDDEN;
  return {
    x: Math.round(box.left * scale),
    y: Math.round(box.top * scale),
    width: Math.round(box.width * scale),
    height: Math.round(box.height * scale),
    covered: dialogOpen || layers.some((layer) => overlaps(layer, box)),
  };
}
