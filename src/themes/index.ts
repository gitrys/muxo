/**
 * Colour schemes (D70, docs/style-guide.md section 3), taken over from MKV Track Worker. Each scheme has a light
 * and a dark version: `src/themes/<id>.css` with the blocks `.theme-<id> { … }` and `.theme-<id>.dark { … }`.
 * The default scheme lives in src/index.css (`:where(:root), .theme-default` and `.dark`) and needs no class on
 * <html>. The ids come from the backend (`ColorScheme`); registry.test.ts checks that every scheme has its file
 * with all variables, contrast.test.ts the contrast of both versions.
 */

import "./warm.css";
import "./nord.css";
import "./catppuccin.css";
import "./graphite.css";
import "./high-contrast.css";
import "./everforest.css";
import "./rose-pine.css";
import "./solarized.css";
import "./tokyo-night.css";

import type { ColorScheme } from "@/bindings";

export const DEFAULT_SCHEME: ColorScheme = "default";

const CLASS_PREFIX = "theme-";

/** Name and short description of every scheme, so a new backend id that is missing here fails the typecheck. */
const SCHEME_INFO: Record<ColorScheme, { label: string; description: string }> = {
  default: { label: "Default", description: "Neutral greys, blue accent" },
  warm: { label: "Warm", description: "Warm greys, muted teal accent" },
  nord: { label: "Nord", description: "Arctic greys, frost blue accent, flat" },
  catppuccin: { label: "Catppuccin", description: "Soft pastels, mauve accent, round" },
  graphite: { label: "Graphite", description: "Neutral greys, orange accent, square" },
  "high-contrast": { label: "High contrast", description: "Black and white, strong colours and borders" },
  everforest: { label: "Everforest", description: "Warm forest greys, green accent" },
  "rose-pine": { label: "Rosé Pine", description: "Muted rose and pine on soft violet greys" },
  solarized: { label: "Solarized", description: "Cream and deep teal, blue accent" },
  "tokyo-night": { label: "Tokyo Night", description: "Deep indigo, bright blue accent" },
};

/** The schemes in the order the picker shows them, the default first. */
export const SCHEMES: readonly { id: ColorScheme; label: string; description: string }[] = (
  [
    "default",
    "warm",
    "nord",
    "catppuccin",
    "graphite",
    "high-contrast",
    "everforest",
    "rose-pine",
    "solarized",
    "tokyo-night",
  ] as const satisfies readonly ColorScheme[]
).map((id) => ({ id, ...SCHEME_INFO[id] }));

export function isScheme(value: unknown): value is ColorScheme {
  return typeof value === "string" && Object.prototype.hasOwnProperty.call(SCHEME_INFO, value);
}

/** Class for an element that shows the scheme; the default has one too, for previews inside another scheme. */
export function schemeClassName(id: ColorScheme): string {
  return `${CLASS_PREFIX}${id}`;
}

/** Puts the scheme's class on `root` (none for the default) and removes any other scheme class. */
export function applySchemeClass(root: HTMLElement, scheme: ColorScheme): void {
  for (const name of [...root.classList]) {
    if (name.startsWith(CLASS_PREFIX)) root.classList.remove(name);
  }
  if (scheme !== DEFAULT_SCHEME) root.classList.add(schemeClassName(scheme));
}
