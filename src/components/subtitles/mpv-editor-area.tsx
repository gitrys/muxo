import { useEffect, useRef } from "react";
import { CircleAlert } from "lucide-react";
import { commands } from "@/bindings";
import { useBackendValue } from "@/hooks/use-backend-value";
import { DIALOG, FLOATING, HIDDEN, placeOf } from "@/lib/mpv-area";

/**
 * mpv in the editor (D109, Windows): a 16:9 place at the top of the Timing tab, above the scenes
 * (their line pickers open downwards, away from it). Muxo shows a child window of its own there
 * that mpv draws into (`--wid`); Windows moves it with Muxo and hides it behind other apps. The
 * page measures the place every frame, so a shift of the layout above it moves the picture too.
 * Hidden (another tab, the list, scrolled away): mpv pauses. Covered by a dropdown, menu, message
 * or dialog: the picture steps aside while it lasts, mpv goes on. The switch is the setting "Show
 * mpv in the editor" (Settings › Tools › mpv); switched off, mpv is a window of its own. Not under
 * Linux: nothing here.
 */
export function MpvEditorArea() {
  const setting = useBackendValue(commands.mpvInEditor, "Show mpv in the editor");
  const on = setting.value?.on === true && setting.value.supported;
  const place = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const element = place.current;
    if (!on || element === null) return;
    let frame = 0;
    let sent = "";
    const check = () => {
      const box = element.getBoundingClientRect();
      const view = element.closest("[role='tabpanel']")?.getBoundingClientRect() ?? box;
      const layers = Array.from(document.querySelectorAll(FLOATING), (layer) => layer.getBoundingClientRect());
      const area = placeOf(box, view, layers, document.querySelector(DIALOG) !== null, window.devicePixelRatio);
      const key = `${area.x},${area.y},${area.width},${area.height},${area.covered}`;
      if (key !== sent) {
        sent = key;
        void commands.mpvPinArea(area);
      }
      frame = requestAnimationFrame(check);
    };
    frame = requestAnimationFrame(check);
    return () => {
      cancelAnimationFrame(frame);
      // Left (another tab, the list, the Remove HI tab): hidden and paused, not closed.
      void commands.mpvPinArea(HIDDEN);
    };
  }, [on]);

  if (setting.value === null || !setting.value.supported) return null;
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
          mpv shows here once it is opened (“Show in mpv”, “Go to line”).
        </div>
      )}
    </div>
  );
}
