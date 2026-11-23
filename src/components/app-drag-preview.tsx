import { useSyncExternalStore } from "react";
import { getAppDragView, subscribeAppDrag } from "@/lib/app-drag";
import { describeDrag } from "@/lib/drop-plan";

/**
 * What is being dragged, next to the pointer (D43): in-app dragging has no native drag image.
 * Taken over from MKV Track Worker (`app-drag-preview.tsx`).
 */
export function AppDragPreview() {
  const view = useSyncExternalStore(subscribeAppDrag, getAppDragView);
  if (!view) return null;
  return (
    <div
      aria-hidden
      className="pointer-events-none fixed z-50 max-w-[24rem] truncate rounded-md border bg-popover px-3 py-1.5 text-xs text-popover-foreground shadow-md"
      style={{ left: view.clientX + 16, top: view.clientY + 22 }}
    >
      {describeDrag(view.items)}
    </div>
  );
}
