import { cn } from "@/lib/utils";
import { zoomLimit } from "@/lib/zoom";
import type { ZoomIndicatorState } from "@/hooks/use-zoom-input";

/**
 * Short display of the interface zoom while zooming with Ctrl + wheel or keys (D72, style guide "Kurzanzeige"),
 * taken over from the old app: floats centred over the header (which must be `relative`) and fades out on its own;
 * it never takes clicks and moves nothing. Stays mounted after the first zoom, so the fade and the screen reader
 * announcement (role="status") work.
 */
export function ZoomIndicator({ zoom, visible }: ZoomIndicatorState) {
  if (zoom === null) return null;
  const limit = zoomLimit(zoom);
  return (
    <div className="pointer-events-none absolute inset-y-0 left-1/2 z-50 flex -translate-x-1/2 items-center">
      <div
        role="status"
        aria-live="polite"
        className={cn(
          "inline-flex h-8 items-center whitespace-nowrap rounded-pill bg-primary px-4 text-sm font-semibold tabular-nums text-primary-foreground shadow-md transition-opacity duration-200",
          visible ? "opacity-100" : "opacity-0",
        )}
      >
        Zoom {zoom} %{limit && <span className="ml-1.5 font-normal opacity-80">({limit})</span>}
      </div>
    </div>
  );
}
