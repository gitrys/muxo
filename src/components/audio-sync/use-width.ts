import { useEffect, useState } from "react";

type Size = { width: number; height: number };

const NONE: Size = { width: 0, height: 0 };

/**
 * The size in CSS pixels of the inside of the element the returned ref is put on, kept current
 * while it is resized; 0 while it is hidden (the tab is not shown) or not there yet.
 */
export function useSize<T extends HTMLElement>(): [(element: T | null) => void, Size] {
  const [element, setElement] = useState<T | null>(null);
  const [size, setSize] = useState<Size>(NONE);
  useEffect(() => {
    if (element === null) return;
    const observer = new ResizeObserver(([entry]) =>
      setSize(entry === undefined ? NONE : { width: entry.contentRect.width, height: entry.contentRect.height }),
    );
    observer.observe(element);
    return () => observer.disconnect();
  }, [element]);
  return [setElement, element === null ? NONE : size];
}

/** The width of [`useSize`]. */
export function useWidth<T extends HTMLElement>(): [(element: T | null) => void, number] {
  const [ref, size] = useSize<T>();
  return [ref, size.width];
}
