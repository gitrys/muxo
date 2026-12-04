import { useEffect, useState } from "react";

/**
 * The width in CSS pixels of the element the returned ref is put on, kept current while it is
 * resized; 0 while it is hidden (the tab is not shown) or not there yet.
 */
export function useWidth<T extends HTMLElement>(): [(element: T | null) => void, number] {
  const [element, setElement] = useState<T | null>(null);
  const [width, setWidth] = useState(0);
  useEffect(() => {
    if (element === null) return;
    const observer = new ResizeObserver(([entry]) => setWidth(entry?.contentRect.width ?? 0));
    observer.observe(element);
    return () => observer.disconnect();
  }, [element]);
  return [setElement, element === null ? 0 : width];
}
