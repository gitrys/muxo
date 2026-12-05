import { useEffect, useRef } from "react";
import { CircleAlert } from "lucide-react";
import { commands } from "@/bindings";
import { useBackendValue } from "@/hooks/use-backend-value";
import { DIALOG, FLOATING, HIDDEN, placeOf } from "@/lib/mpv-area";

/**
 * mpv inside Muxo (D109, Windows): a 16:9 place at the top of the Timing tab, above the scenes
 * (their line pickers open downwards, away from it), and at the top right of Audio sync (D146).
 * Muxo shows a child window of its own there that mpv draws into (`--wid`); Windows moves it with
 * Muxo and hides it behind other apps. The page measures the place every frame, so a shift of the
 * layout above it moves the picture too. Hidden (another tab, the list, scrolled away): mpv
 * pauses. Covered by a dropdown, menu, message or dialog: the picture steps aside while it lasts,
 * mpv goes on. The switch is the setting "Show mpv inside Muxo" (Settings › Tools › mpv); switched
 * off, mpv is a window of its own. Not under Linux: nothing here. `active`: its tab is shown (the
 * tabs stay loaded, hidden, D108 addendum); hidden it measures nothing, and shown again it reads
 * the setting again. One tab shows at a time, so the two places never compete. `placeholder`:
 * what opens mpv there.
 */
export function MpvEditorArea({
  active,
  placeholder,
  onPlace,
}: {
  active: boolean;
  placeholder: string;
  /** Whether the place is shown now, told once Muxo's child window stands there (D146 addendum 2). */
  onPlace?: (shown: boolean) => void;
}) {
  const setting = useBackendValue(commands.mpvInEditor, "Show mpv inside Muxo");
  const on = setting.value?.on === true && setting.value.supported;
  const place = useRef<HTMLDivElement>(null);

  // Shown again: the setting may have changed in Settings › Tools meanwhile.
  const reload = useRef(setting.reload);
  const told = useRef(onPlace);
  useEffect(() => {
    reload.current = setting.reload;
    told.current = onPlace;
  });
  const wasActive = useRef(active);
  useEffect(() => {
    if (active && !wasActive.current) reload.current();
    wasActive.current = active;
  }, [active]);

  useEffect(() => {
    const element = place.current;
    if (!on || !active || element === null) return;
    let frame = 0;
    let sent = "";
    let shown = false;
    const check = () => {
      const box = element.getBoundingClientRect();
      const view = element.closest("[role='tabpanel']")?.getBoundingClientRect() ?? box;
      const layers = Array.from(document.querySelectorAll(FLOATING), (layer) => layer.getBoundingClientRect());
      const area = placeOf(box, view, layers, document.querySelector(DIALOG) !== null, window.devicePixelRatio);
      const key = `${area.x},${area.y},${area.width},${area.height},${area.covered}`;
      if (key !== sent) {
        sent = key;
        const visible = (area.width ?? 0) >= 1 && (area.height ?? 0) >= 1;
        void commands.mpvPinArea(area).then(() => {
          if (visible !== shown && frame !== 0) {
            shown = visible;
            told.current?.(visible);
          }
        });
      }
      frame = requestAnimationFrame(check);
    };
    frame = requestAnimationFrame(check);
    return () => {
      cancelAnimationFrame(frame);
      frame = 0;
      // Left (another tab, the list, the Remove HI tab): hidden and paused, not closed.
      void commands.mpvPinArea(HIDDEN);
      if (shown) told.current?.(false);
    };
  }, [on, active]);

  if (setting.value === null) {
    if (setting.error !== null) return null;
    // Until the setting is read: its place as it will most likely be (on by default), so the scenes
    // below do not move down when it comes.
    return (
      <div className="mb-3 flex flex-col gap-2" aria-hidden>
        <div className="h-4" />
        <div className="aspect-video w-full max-w-4xl rounded-md border border-dashed bg-muted/30" />
      </div>
    );
  }
  if (!setting.value.supported) return null;
  return (
    <div className="mb-3 flex flex-col gap-2">
      <label className="flex items-center gap-1.5 text-xs text-muted-foreground">
        <input
          type="checkbox"
          className="size-4 accent-primary"
          checked={setting.value.on}
          disabled={setting.busy}
          onChange={(e) => {
            const next = e.target.checked;
            void setting.save(() => commands.setMpvInEditor(next));
          }}
        />
        Show mpv here
      </label>
      {setting.error !== null && (
        <p role="alert" className="flex items-center gap-1.5 text-xs text-destructive">
          <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
          {setting.error}
        </p>
      )}
      {on && (
        <div
          ref={place}
          className="flex aspect-video w-full max-w-4xl items-center justify-center rounded-md border border-dashed bg-muted/30 text-xs text-muted-foreground"
        >
          {placeholder}
        </div>
      )}
    </div>
  );
}
