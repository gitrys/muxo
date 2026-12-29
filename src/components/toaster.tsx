import { useSyncExternalStore } from "react";
import { Info, TriangleAlert, X } from "lucide-react";
import { CopyButton } from "@/components/copy-button";
import { Button } from "@/components/ui/button";
import { currentToasts, dismissToast, holdToast, releaseToast, subscribeToasts } from "@/lib/toasts";

/**
 * The toasts in the bottom right corner of the window (D33), newest at the bottom. The text takes
 * the full width beside Dismiss; the action and "Copy" stand in a row below it, so a long notice
 * is not squeezed into a narrow column. A toast without them stays one row.
 */
export function Toaster() {
  const toasts = useSyncExternalStore(subscribeToasts, currentToasts);
  return (
    <div
      aria-live="polite"
      aria-label="Messages"
      className="pointer-events-none fixed right-4 bottom-14 z-50 flex w-96 max-w-[calc(100vw-2rem)] flex-col gap-2"
    >
      {toasts.map((toast) => {
        const copy = toast.tone === "warning";
        return (
          <div
            key={toast.id}
            role="status"
            // An info waits while the mouse is over it or the focus is in it (WCAG 2.2.1, ta02 F5).
            onMouseEnter={() => holdToast(toast.id, "pointer")}
            onMouseLeave={() => releaseToast(toast.id, "pointer")}
            onFocus={() => holdToast(toast.id, "focus")}
            onBlur={(event) => {
              if (!event.currentTarget.contains(event.relatedTarget)) releaseToast(toast.id, "focus");
            }}
            className="pointer-events-auto flex flex-col gap-1 rounded-lg border bg-card px-3 py-2 text-sm shadow-lg"
          >
            <div className="flex items-start gap-2.5">
              {toast.tone === "warning" ? (
                <TriangleAlert className="mt-0.5 h-4 w-4 shrink-0 text-warning" aria-hidden />
              ) : (
                <Info className="mt-0.5 h-4 w-4 shrink-0 text-primary" aria-hidden />
              )}
              {/* A long text scrolls, so Dismiss and the buttons stay in the window (D223). */}
              <span className="max-h-60 min-w-0 flex-1 overflow-y-auto select-text break-words">{toast.text}</span>
              <Button
                size="icon"
                variant="ghost"
                className="-my-1 -mr-1 size-7 shrink-0"
                onClick={() => dismissToast(toast.id)}
                aria-label="Dismiss"
              >
                <X aria-hidden />
              </Button>
            </div>
            {(toast.action || copy) && (
              // Indented so the labels of the ghost buttons line up with the text above.
              <div className="flex items-center gap-1 pl-4.5">
                {toast.action && (
                  <Button
                    size="sm"
                    variant="ghost"
                    className="h-7 shrink-0 px-2 text-xs"
                    onClick={() => {
                      toast.action?.run();
                      dismissToast(toast.id);
                    }}
                  >
                    {toast.action.label}
                  </Button>
                )}
                {copy && <CopyButton text={toast.full ?? toast.text} className="my-0" />}
              </div>
            )}
          </div>
        );
      })}
    </div>
  );
}
