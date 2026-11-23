import type { PointerEvent } from "react";
import { beginAppDrag, cancelAppDrag, dropAppDrag, moveAppDrag, type DragItem } from "./app-drag";
import { showToast } from "./toasts";

// Taken over from MKV Track Worker (`lib/app-drag-source.ts`), D43.

/** Movement before a press becomes a drag; below it, click, double-click and Ctrl/Shift stay clicks. */
export const APP_DRAG_THRESHOLD_PX = 4;

/** Upper bound of entries in one drag. */
export const MAX_DRAG_ITEMS = 200;

/**
 * Makes an element a source for in-app dragging. The listeners live on window from the press until
 * release or cancel, so the drag goes on if the source row re-renders or scrolls away.
 * Cancel: Esc, pointercancel, the window losing focus. Release over no zone: nothing happens.
 */
export function appDragSource(getItems: () => DragItem[]): { onPointerDown: (e: PointerEvent) => void } {
  const onPointerDown = (e: PointerEvent) => {
    if (e.button !== 0 || !e.isPrimary || e.pointerType === "touch") return;
    const startX = e.clientX;
    const startY = e.clientY;
    let dragging = false;

    const stop = () => {
      window.removeEventListener("pointermove", onMove);
      window.removeEventListener("pointerup", onUp);
      window.removeEventListener("pointercancel", onCancel);
      window.removeEventListener("blur", onCancel);
      window.removeEventListener("keydown", onKeyDown, true);
    };

    const onMove = (ev: globalThis.PointerEvent) => {
      if (!dragging) {
        if (Math.hypot(ev.clientX - startX, ev.clientY - startY) < APP_DRAG_THRESHOLD_PX) return;
        const items = getItems();
        if (items.length === 0) {
          stop();
          return;
        }
        if (items.length > MAX_DRAG_ITEMS) {
          stop();
          showToast(`Drag at most ${MAX_DRAG_ITEMS} entries at once.`, "warning");
          return;
        }
        dragging = true;
        beginAppDrag(items, ev.clientX, ev.clientY);
        return;
      }
      moveAppDrag(ev.clientX, ev.clientY);
    };

    const onUp = (ev: globalThis.PointerEvent) => {
      stop();
      if (!dragging) return;
      suppressNextClick();
      dropAppDrag(ev.clientX, ev.clientY);
    };

    const onCancel = () => {
      stop();
      if (dragging) cancelAppDrag();
    };

    const onKeyDown = (ev: KeyboardEvent) => {
      if (!dragging || ev.key !== "Escape") return;
      // The drag owns Esc: it must not also clear a selection or close something.
      ev.preventDefault();
      ev.stopPropagation();
      onCancel();
    };

    window.addEventListener("pointermove", onMove);
    window.addEventListener("pointerup", onUp);
    window.addEventListener("pointercancel", onCancel);
    window.addEventListener("blur", onCancel);
    window.addEventListener("keydown", onKeyDown, true);
  };

  return { onPointerDown };
}

/**
 * The click that follows the release of a drag must not select a row or press a button where the
 * pointer ended up. It is dispatched right after pointerup, before any timer runs.
 */
function suppressNextClick(): void {
  const swallow = (ev: MouseEvent) => {
    ev.preventDefault();
    ev.stopPropagation();
  };
  window.addEventListener("click", swallow, true);
  setTimeout(() => window.removeEventListener("click", swallow, true), 0);
}
