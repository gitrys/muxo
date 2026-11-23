import { useEffect } from "react";
import { selectsText } from "@/lib/select-all";

/**
 * Ctrl+A selects no page text (paths, track titles) outside text fields. React's handlers run
 * first, so a list that uses Ctrl+A itself keeps it.
 */
export function useNoPageSelectAll() {
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.defaultPrevented || !(event.ctrlKey || event.metaKey) || event.key.toLowerCase() !== "a") return;
      const target = event.target instanceof HTMLElement ? event.target : null;
      if (!selectsText(target)) event.preventDefault();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);
}
