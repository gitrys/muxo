import { useEffect } from "react";
import { keepsBrowserMenu } from "@/lib/browser-menu";

/**
 * No browser right-click menu in the app (D94), except in text fields and on selectable text
 * (`keepsBrowserMenu`). Muxo's own menus have taken the event before (Radix prevents the default),
 * so they open as before; elsewhere a right-click shows nothing.
 */
export function useNoBrowserMenu() {
  useEffect(() => {
    const onMenu = (event: MouseEvent) => {
      if (event.defaultPrevented) return;
      if (keepsBrowserMenu(event.target instanceof Element ? event.target : null)) return;
      event.preventDefault();
    };
    document.addEventListener("contextmenu", onMenu);
    return () => document.removeEventListener("contextmenu", onMenu);
  }, []);
}
