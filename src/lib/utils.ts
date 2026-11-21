import { clsx, type ClassValue } from "clsx";
import { extendTailwindMerge } from "tailwind-merge";

// tailwind-merge only knows Tailwind's own classes. `rounded-pill` is our own utility (src/index.css),
// so without this it would not replace another `rounded-*` class and both would end up in the output.
// `text-2xs` is already recognised as a font size.
const twMerge = extendTailwindMerge({
  extend: {
    classGroups: {
      rounded: [{ rounded: ["pill"] }],
    },
  },
});

/** Joins class names; later Tailwind classes override earlier ones of the same kind. */
export function cn(...inputs: ClassValue[]): string {
  return twMerge(clsx(inputs));
}
