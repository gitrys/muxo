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

import type { ColorScheme, CustomFont, CustomLook, CustomPills, CustomRadius } from "@/bindings";

export const DEFAULT_SCHEME: ColorScheme = "default";

const CLASS_PREFIX = "theme-";

/** Whether `value` is one of the keys of `info` (own keys only, so "toString" is none). */
const has = (info: object, value: unknown): value is string =>
  typeof value === "string" && Object.prototype.hasOwnProperty.call(info, value);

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
  return has(SCHEME_INFO, value);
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

// --- Custom look (D71) ----------------------------------------------------------------------------------------

/**
 * Choices of the Custom look, in the order Settings shows them; the first is the default and changes nothing.
 * Every other id becomes `data-font` / `data-radius` / `data-pills` on <html>, with one rule each in src/index.css
 * (registry.test.ts checks both ways). A `Record` per list, so a new backend id that is missing here fails the
 * typecheck.
 */
const FONT_INFO: Record<CustomFont, { label: string; family?: string }> = {
  system: { label: "System" },
  "segoe-variable": { label: "Segoe UI Variable", family: "Segoe UI Variable Text" },
  arial: { label: "Arial", family: "Arial" },
  verdana: { label: "Verdana", family: "Verdana" },
  tahoma: { label: "Tahoma", family: "Tahoma" },
  trebuchet: { label: "Trebuchet MS", family: "Trebuchet MS" },
  calibri: { label: "Calibri", family: "Calibri" },
  bahnschrift: { label: "Bahnschrift", family: "Bahnschrift" },
  "cascadia-mono": { label: "Cascadia Mono (monospace)", family: "Cascadia Mono" },
  consolas: { label: "Consolas (monospace)", family: "Consolas" },
};

/** `value`: the --radius the option sets (src/index.css), for the corner preview; none for "as scheme". */
const RADIUS_INFO: Record<CustomRadius, { label: string; description: string; value?: string }> = {
  scheme: { label: "As scheme", description: "Corners of the base scheme" },
  square: { label: "Square", description: "No rounding at all", value: "0rem" },
  slight: { label: "Slight", description: "Like Graphite", value: "0.25rem" },
  normal: { label: "Normal", description: "Like Default", value: "0.5rem" },
  round: { label: "Round", description: "Like Catppuccin", value: "0.75rem" },
};

const PILLS_INFO: Record<CustomPills, { label: string }> = {
  round: { label: "Round" },
  corners: { label: "Like corners" },
};

/** `family`: the first font of the stack in src/index.css, to show each option in its own font. */
export const FONT_OPTIONS = (
  [
    "system",
    "segoe-variable",
    "arial",
    "verdana",
    "tahoma",
    "trebuchet",
    "calibri",
    "bahnschrift",
    "cascadia-mono",
    "consolas",
  ] as const satisfies readonly CustomFont[]
).map((id) => ({ id, ...FONT_INFO[id] }));

export const RADIUS_OPTIONS = (
  ["scheme", "square", "slight", "normal", "round"] as const satisfies readonly CustomRadius[]
).map((id) => ({ id, ...RADIUS_INFO[id] }));

export const PILLS_OPTIONS = (["round", "corners"] as const satisfies readonly CustomPills[]).map((id) => ({
  id,
  ...PILLS_INFO[id],
}));

/** What <html> shows: the scheme's colours plus the Custom choices that change something. */
export interface Look {
  scheme: ColorScheme;
  font?: CustomFont;
  radius?: CustomRadius;
  pills?: CustomPills;
}

/** The look of a setting: its scheme, or with Custom on the base scheme and the chosen overrides. */
export function resolveLook(appearance: { scheme: ColorScheme; custom: CustomLook }): Look {
  const { custom } = appearance;
  if (!custom.on) return { scheme: appearance.scheme };
  const look: Look = { scheme: custom.base };
  if (custom.font !== FONT_OPTIONS[0].id) look.font = custom.font;
  if (custom.radius !== RADIUS_OPTIONS[0].id) look.radius = custom.radius;
  if (custom.pills !== PILLS_OPTIONS[0].id) look.pills = custom.pills;
  return look;
}

/** A look read back from storage, every field checked: an unknown scheme is the default, an unknown choice none. */
export function parseLook(value: unknown): Look {
  const raw = value !== null && typeof value === "object" ? (value as Record<string, unknown>) : {};
  const look: Look = { scheme: isScheme(raw.scheme) ? raw.scheme : DEFAULT_SCHEME };
  if (has(FONT_INFO, raw.font) && raw.font !== FONT_OPTIONS[0].id) look.font = raw.font as CustomFont;
  if (has(RADIUS_INFO, raw.radius) && raw.radius !== RADIUS_OPTIONS[0].id) look.radius = raw.radius as CustomRadius;
  if (has(PILLS_INFO, raw.pills) && raw.pills !== PILLS_OPTIONS[0].id) look.pills = raw.pills as CustomPills;
  return look;
}

/**
 * Shows a look on `root`: the scheme's class plus data-font / data-radius / data-pills. Attributes not in the
 * look are removed, so turning Custom off leaves nothing behind.
 */
export function applyLookTo(root: HTMLElement, look: Look): void {
  applySchemeClass(root, look.scheme);
  for (const key of ["font", "radius", "pills"] as const) {
    const value = look[key];
    if (value) root.setAttribute(`data-${key}`, value);
    else root.removeAttribute(`data-${key}`);
  }
}
