import { useRef, useState, type KeyboardEvent, type PointerEvent } from "react";
import { DEFAULT_WIDTH, MAX_WIDTH, MIN_WIDTH, clampWidth } from "@/lib/folder-sidebar";
import { cn } from "@/lib/utils";

// Taken over from MKV Track Worker (folder-sidebar/resize-handle.tsx).

/** Pixels per arrow key press. */
const KEYBOARD_STEP = 16;

type ResizeHandleProps = {
  width: number;
  /** The width while dragging; only the sidebar changes. */
  onPreview: (width: number) => void;
  /** The width when released or set by key: saved. */
  onCommit: (width: number) => void;
};

/** The right edge of the folder sidebar; dragging to the right makes it wider. */
export function ResizeHandle({ width, onPreview, onCommit }: ResizeHandleProps) {
  const start = useRef<{ x: number; width: number } | null>(null);
  const [dragging, setDragging] = useState(false);

  const widthAt = (clientX: number) => (start.current ? clampWidth(start.current.width + (clientX - start.current.x)) : width);

  const onPointerDown = (e: PointerEvent) => {
    if (e.button !== 0) return;
    e.preventDefault();
    start.current = { x: e.clientX, width };
    setDragging(true);
    e.currentTarget.setPointerCapture(e.pointerId);
  };

  const finish = (e: PointerEvent) => {
    if (!start.current) return;
    const next = widthAt(e.clientX);
    start.current = null;
    setDragging(false);
    e.currentTarget.releasePointerCapture(e.pointerId);
    onCommit(next);
  };

  const onKeyDown = (e: KeyboardEvent) => {
    let next: number | null = null;
    if (e.key === "ArrowRight") next = width + KEYBOARD_STEP;
    else if (e.key === "ArrowLeft") next = width - KEYBOARD_STEP;
    else if (e.key === "Home") next = DEFAULT_WIDTH;
    if (next === null) return;
    e.preventDefault();
    onCommit(clampWidth(next));
  };

  return (
    <div
      role="separator"
      aria-orientation="vertical"
      aria-label="Resize the folder sidebar"
      aria-valuemin={MIN_WIDTH}
      aria-valuemax={MAX_WIDTH}
      aria-valuenow={width}
      tabIndex={0}
      title="Drag to resize · double-click for the default width"
      onPointerDown={onPointerDown}
      onPointerMove={(e) => start.current && onPreview(widthAt(e.clientX))}
      onPointerUp={finish}
      onPointerCancel={finish}
      onDoubleClick={() => onCommit(DEFAULT_WIDTH)}
      onKeyDown={onKeyDown}
      className="group absolute top-0 -right-1 bottom-0 z-10 flex w-2 cursor-col-resize touch-none justify-center focus-visible:outline-hidden"
    >
      <span
        className={cn(
          "h-full w-px transition-colors",
          dragging ? "bg-primary" : "bg-transparent group-hover:bg-primary/60 group-focus-visible:bg-ring",
        )}
      />
    </div>
  );
}
