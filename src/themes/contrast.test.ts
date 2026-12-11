/**
 * Every colour scheme (D76) must stay readable for all pairs the style guide uses (docs/style-guide.md,
 * sections 2 and 3): WCAG AA 4.5:1 for text, 3:1 for the muted surface, focus ring and icons. Meaning colours
 * are used as text on cards and on their own 15 % tint (pills, banners), and as solid fills under their
 * -foreground. Values are read from the CSS, so a token change is checked directly. Taken over from the old app.
 */
import { describe, expect, it } from "vitest";

type Rgb = [number, number, number];

/** The files as text, read by Vite (no Node types in src/). */
const SCHEME_FILES = import.meta.glob<string>("./*.css", { query: "?raw", import: "default", eager: true });
const INDEX_CSS = import.meta.glob<string>("../index.css", { query: "?raw", import: "default", eager: true });

/** Default scheme selectors in src/index.css (`.theme-default` lets previews show it, src/themes/index.ts). */
const DEFAULT_LIGHT = ":where(:root), .theme-default";

function readTokens(source: string | undefined, file: string, selector: string): Record<string, string> {
  const css = (source ?? "").replace(/\r\n/g, "\n").replace(/\/\*[\s\S]*?\*\//g, "");
  const start = css.indexOf(`${selector} {`);
  if (start < 0) throw new Error(`${selector} block not found in ${file}`);
  const body = css.slice(start, css.indexOf("}", start));
  return Object.fromEntries([...body.matchAll(/--([\w-]+):\s*([^;]+);/g)].map((m) => [m[1], m[2].trim()]));
}

/** Parses the token format "H S% L%" into sRGB 0..255. */
function hslToRgb(value: string | undefined): Rgb {
  const m = /^([\d.]+)\s+([\d.]+)%\s+([\d.]+)%$/.exec(value ?? "");
  if (!m) throw new Error(`Unexpected HSL token value: "${value}"`);
  const h = Number(m[1]);
  const s = Number(m[2]) / 100;
  const l = Number(m[3]) / 100;
  const k = (n: number) => (n + h / 30) % 12;
  const a = s * Math.min(l, 1 - l);
  const f = (n: number) => l - a * Math.max(-1, Math.min(k(n) - 3, Math.min(9 - k(n), 1)));
  return [f(0) * 255, f(8) * 255, f(4) * 255];
}

function luminance([r, g, b]: Rgb): number {
  const lin = (c: number) => {
    const v = c / 255;
    return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b);
}

function contrastRgb(fg: Rgb, bg: Rgb): number {
  const a = luminance(fg);
  const b = luminance(bg);
  return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
}

const contrast = (fg: string | undefined, bg: string | undefined) => contrastRgb(hslToRgb(fg), hslToRgb(bg));

/** `bg-{token}/15` over a surface, as the browser composites it. */
function tint(token: string | undefined, surface: string | undefined, alpha = 0.15): Rgb {
  const c = hslToRgb(token);
  const s = hslToRgb(surface);
  return [0, 1, 2].map((i) => c[i] * alpha + s[i] * (1 - alpha)) as Rgb;
}

const indexCss = INDEX_CSS["../index.css"];
const VERSIONS: [name: string, source: string | undefined, file: string, selector: string][] = [
  ["default light", indexCss, "src/index.css", DEFAULT_LIGHT],
  ["default dark", indexCss, "src/index.css", ".dark"],
  ...Object.entries(SCHEME_FILES).flatMap(([key, source]): [string, string, string, string][] => {
    const id = key.replace(/^\.\//, "").replace(/\.css$/, "");
    return [
      [`${id} light`, source, `src/themes/${id}.css`, `.theme-${id}`],
      [`${id} dark`, source, `src/themes/${id}.css`, `.theme-${id}.dark`],
    ];
  }),
];
const MEANING_COLORS = ["primary", "destructive", "success", "warning"] as const;
const CATEGORY_COLORS = ["category-video", "category-audio", "category-subtitle"] as const;

describe.each(VERSIONS)("%s: all style-guide pairs", (_name, source, file, selector) => {
  const t = readTokens(source, file, selector);

  it.each(["background", "card", "popover", "muted"])("foreground on --%s (4.5:1)", (surface) => {
    expect(contrast(t.foreground, t[surface])).toBeGreaterThanOrEqual(4.5);
  });

  it.each(["background", "card", "popover"])("muted-foreground on --%s (4.5:1)", (surface) => {
    expect(contrast(t["muted-foreground"], t[surface])).toBeGreaterThanOrEqual(4.5);
  });

  it("muted-foreground on --muted (3:1)", () => {
    expect(contrast(t["muted-foreground"], t.muted)).toBeGreaterThanOrEqual(3);
  });

  it.each([...MEANING_COLORS, "secondary", "accent"])("%s-foreground on its solid fill (4.5:1)", (token) => {
    expect(contrast(t[`${token}-foreground`], t[token])).toBeGreaterThanOrEqual(4.5);
  });

  it.each(MEANING_COLORS)("text-%s on --card (4.5:1)", (token) => {
    expect(contrast(t[token], t.card)).toBeGreaterThanOrEqual(4.5);
  });

  it.each(MEANING_COLORS)("text-%s on its own 15%% tint over --card (4.5:1)", (token) => {
    expect(contrastRgb(hslToRgb(t[token]), tint(t[token], t.card))).toBeGreaterThanOrEqual(4.5);
  });

  it("focus ring on --background (3:1)", () => {
    expect(contrast(t.ring, t.background)).toBeGreaterThanOrEqual(3);
  });

  // Highlighted menu entry (lib/focus.ts MENU_ITEM_HIGHLIGHT): the bar in --primary carries the focus.
  it("menu highlight bar on --popover (3:1)", () => {
    expect(contrast(t.primary, t.popover)).toBeGreaterThanOrEqual(3);
  });

  it.each(CATEGORY_COLORS)("%s icon on --card and on its own 15%% tint (3:1)", (token) => {
    expect(contrast(t[token], t.card)).toBeGreaterThanOrEqual(3);
    expect(contrastRgb(hslToRgb(t[token]), tint(t[token], t.card))).toBeGreaterThanOrEqual(3);
  });
});
