import { useSyncExternalStore } from "react";
import { Info, TriangleAlert, X } from "lucide-react";
import { CopyButton } from "@/components/copy-button";
import { Button } from "@/components/ui/button";
import { currentToasts, dismissToast, subscribeToasts } from "@/lib/toasts";

/** The toasts in the bottom right corner of the window (D33), newest at the bottom. */
export function Toaster() {
  const toasts = useSyncExternalStore(subscribeToasts, currentToasts);
  return (
    <div
      aria-live="polite"
      aria-label="Messages"
      className="pointer-events-none fixed right-4 bottom-14 z-50 flex w-96 max-w-[calc(100vw-2rem)] flex-col gap-2"
    >
      {toasts.map((toast) => (
        <div
          key={toast.id}
          role="status"
          className="pointer-events-auto flex items-start gap-2.5 rounded-lg border bg-card px-3 py-2 text-sm shadow-lg"
        >
          {toast.tone === "warning" ? (
            <TriangleAlert className="mt-0.5 h-4 w-4 shrink-0 text-warning" aria-hidden />
          ) : (
            <Info className="mt-0.5 h-4 w-4 shrink-0 text-primary" aria-hidden />
          )}
          <span className="min-w-0 flex-1 select-text break-words">{toast.text}</span>
          {toast.action && (
            <Button
              size="sm"
              variant="ghost"
              className="-my-1 h-7 shrink-0 px-2 text-xs"
              onClick={() => {
                toast.action?.run();
                dismissToast(toast.id);
              }}
            >
              {toast.action.label}
            </Button>
          )}
          {toast.tone === "warning" && <CopyButton text={toast.text} />}
          <Button
            size="icon"
            variant="ghost"
            className="-my-1 size-7 shrink-0"
            onClick={() => dismissToast(toast.id)}
            aria-label="Dismiss"
          >
            <X aria-hidden />
          </Button>
        </div>
      ))}
    </div>
  );
}
