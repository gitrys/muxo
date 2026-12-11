import { useRef, useState, type KeyboardEvent, type PointerEvent } from "react";
import { cn } from "@/lib/utils";

// Taken over from MKV Track Worker (folder-sidebar/resize-handle.tsx); made general for the
// folder sidebar and the areas of Audio sync (D175).

/** Pixels per arrow key press. */
const KEYBOARD_STEP = 16;

type ResizeHandleProps = {
  /** "vertical": a line between columns, dragged sideways; "horizontal": between rows. */
  orientation: "vertical" | "horizontal";
  value: number;
  min: number;
  max: number;
  /** The size a double-click (and Home) sets. */
  defaultValue: number;
  /** 1: dragging right or down makes it bigger; -1: dragging left or up does. */
  grow: 1 | -1;
  label: string;
  /** Arrow keys and Home on the focused handle; without it the handle takes no focus. */
  keyboard?: boolean;
  /** Where the handle lies, e.g. at the edge of the area it resizes. */
  className?: string;
  /** The size while dragging; only the area changes. */
  onPreview: (value: number) => void;
  /** The size when released, double-clicked or set by key: saved. */
  onCommit: (value: number) => void;
};

/** A line to drag that resizes the area beside it. */
export function ResizeHandle({
  orientation,
  value,
  min,
  max,
  defaultValue,
  grow,
  label,
  keyboard = false,
  className,
  onPreview,
  onCommit,
}: ResizeHandleProps) {
  const start = useRef<{ at: number; value: number } | null>(null);
  const [dragging, setDragging] = useState(false);
  const vertical = orientation === "vertical";
  const clamp = (next: number) => Math.round(Math.min(max, Math.max(min, next)));
  const pointAt = (e: PointerEvent) => (vertical ? e.clientX : e.clientY);
  const valueAt = (e: PointerEvent) =>
    start.current ? clamp(start.current.value + grow * (pointAt(e) - start.current.at)) : value;

  const onPointerDown = (e: PointerEvent) => {
    if (e.button !== 0) return;
    e.preventDefault();
    start.current = { at: pointAt(e), value };
    setDragging(true);
    e.currentTarget.setPointerCapture(e.pointerId);
  };

  const finish = (e: PointerEvent) => {
    if (!start.current) return;
    const next = valueAt(e);
    start.current = null;
    setDragging(false);
    e.currentTarget.releasePointerCapture(e.pointerId);
    onCommit(next);
  };

  const onKeyDown = (e: KeyboardEvent) => {
    const [less, more] = vertical ? ["ArrowLeft", "ArrowRight"] : ["ArrowUp", "ArrowDown"];
    let next: number | null = null;
    if (e.key === more) next = value + grow * KEYBOARD_STEP;
    else if (e.key === less) next = value - grow * KEYBOARD_STEP;
    else if (e.key === "Home") next = defaultValue;
    if (next === null) return;
    e.preventDefault();
    onCommit(clamp(next));
  };

  return (
    <div
      role="separator"
      aria-orientation={orientation}
      aria-label={label}
      aria-valuemin={min}
      aria-valuemax={max}
      aria-valuenow={value}
      tabIndex={keyboard ? 0 : undefined}
      title={`Drag to resize · double-click for the default ${vertical ? "width" : "height"}`}
      onPointerDown={onPointerDown}
      onPointerMove={(e) => start.current && onPreview(valueAt(e))}
      onPointerUp={finish}
      onPointerCancel={finish}
      onDoubleClick={() => onCommit(defaultValue)}
      onKeyDown={keyboard ? onKeyDown : undefined}
      className={cn(
        "group z-10 flex touch-none justify-center focus-visible:outline-hidden",
        vertical ? "w-2 cursor-col-resize" : "h-2 cursor-row-resize flex-col",
        className,
      )}
    >
      <span
        className={cn(
          "transition-colors",
          vertical ? "h-full w-px group-focus-visible:w-0.5" : "h-px w-full group-focus-visible:h-0.5",
          dragging ? "bg-primary" : "bg-transparent group-hover:bg-primary/60 group-focus-visible:bg-ring",
        )}
      />
    </div>
  );
}
