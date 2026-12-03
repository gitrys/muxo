import { useEffect } from "react";
import { Pin } from "lucide-react";
import { commands } from "@/bindings";
import { Button } from "@/components/ui/button";
import { useBackendValue } from "@/hooks/use-backend-value";
import { showToast } from "@/lib/toasts";

/**
 * The header's pin (D135): keeps Muxo's window above all others. The backend sets it, saves it
 * with the window's place and answers with what the window does now. Where the system does not
 * allow it (Wayland), the pin is locked and its title says why.
 */
export function OnTopToggle() {
  const onTop = useBackendValue(commands.onTop, "Keep on top");
  const { error } = onTop;
  useEffect(() => {
    if (error !== null) showToast(error, "warning");
  }, [error]);

  const on = onTop.value?.on === true;
  const blocked = onTop.value?.blocked ?? null;
  // The name stays; aria-pressed says whether it is on.
  const title = blocked ?? (on ? "Muxo stays on top of other windows (click to stop)" : "Keep Muxo on top of other windows");
  return (
    <Button
      size="icon-sm"
      variant="ghost"
      aria-label="Keep Muxo on top"
      aria-pressed={on}
      title={title}
      // Until the state is read there is nothing to switch.
      disabled={onTop.value === null || onTop.busy || blocked !== null}
      onClick={() => void onTop.save(() => commands.setOnTop(!on))}
      className={on ? "bg-accent" : undefined}
    >
      {/* Filled while pinned, like a pressed button. */}
      <Pin aria-hidden fill={on ? "currentColor" : "none"} />
    </Button>
  );
}
