/**
 * Colour schemes (D76): the list in index.ts, the CSS files and their variables must match. A scheme block that
 * misses a variable would silently show the default colour there. Taken over from the old app.
 */
import { describe, expect, it } from "vitest";
import { DEFAULT_SCHEME, FONT_OPTIONS, PILLS_OPTIONS, RADIUS_OPTIONS, SCHEMES, isScheme } from "./index";

/** The files as text, read by Vite (no Node types in src/). */
const SCHEME_FILES = import.meta.glob<string>("./*.css", { query: "?raw", import: "default", eager: true });
const INDEX_CSS = import.meta.glob<string>("../index.css", { query: "?raw", import: "default", eager: true });
const INDEX_TS = import.meta.glob<string>("./index.ts", { query: "?raw", import: "default", eager: true });

/** Light block of the default scheme in src/index.css (zero-specificity root, plus a class for previews). */
const DEFAULT_LIGHT = ":where(:root), .theme-default";

/** CSS with LF line ends (Git may check files out with CRLF) and without comments. */
function cleanCss(css: string | undefined): string {
  return (css ?? "").replace(/\r\n/g, "\n").replace(/\/\*[\s\S]*?\*\//g, "");
}

/** Every variable a scheme sets (docs/style-guide.md, section 3); the form tokens and --chart-* are optional. */
const REQUIRED = [
  "background", "foreground", "card", "card-foreground", "popover", "popover-foreground",
  "primary", "primary-foreground", "secondary", "secondary-foreground", "muted", "muted-foreground",
  "accent", "accent-foreground", "destructive", "destructive-foreground", "success", "success-foreground",
  "warning", "warning-foreground", "border", "input", "ring",
  "category-video", "category-audio", "category-subtitle",
];

/**
 * Form tokens (style guide 3): optional for a scheme, set by the default. They belong in the light block only,
 * which applies to both versions; otherwise corners or shadows would change with light/dark.
 */
const FORM_TOKENS = ["radius", "radius-pill", "shadow-sm", "shadow", "shadow-md", "shadow-lg", "shadow-xl"];

function block(css: string, selector: string): Record<string, string> | null {
  const start = css.indexOf(`${selector} {`);
  if (start < 0) return null;
  const body = css.slice(start, css.indexOf("}", start));
  return Object.fromEntries([...body.matchAll(/--([\w-]+):\s*([^;]+);/g)].map((m) => [m[1], m[2].trim()]));
}

const missing = (vars: Record<string, string> | null) => REQUIRED.filter((v) => !vars || !(v in vars));
const formTokensIn = (vars: Record<string, string> | null) => Object.keys(vars ?? {}).filter((v) => FORM_TOKENS.includes(v));

const files = Object.keys(SCHEME_FILES).map((key) => key.replace(/^\.\//, ""));
const listed = SCHEMES.map((s) => s.id).filter((id) => id !== DEFAULT_SCHEME);
const indexSource = INDEX_TS["./index.ts"] ?? "";
const indexCss = cleanCss(INDEX_CSS["../index.css"]);
const schemeCss = (id: string) => cleanCss(SCHEME_FILES[`./${id}.css`]);

describe("colour scheme registry", () => {
  it("lists the default scheme first, with unique ids the backend knows", () => {
    expect(SCHEMES[0]?.id).toBe(DEFAULT_SCHEME);
    expect(new Set(SCHEMES.map((s) => s.id)).size).toBe(SCHEMES.length);
    for (const scheme of SCHEMES) expect(isScheme(scheme.id)).toBe(true);
    expect(isScheme("sepia")).toBe(false);
  });

  it("has a CSS file for every listed scheme and lists every file", () => {
    expect(files.map((f) => f.replace(/\.css$/, "")).sort()).toEqual([...listed].sort());
  });

  it("imports every scheme file, so it ends up in the build", () => {
    for (const file of files) expect(indexSource, `missing import "./${file}"`).toContain(`import "./${file}";`);
  });

  it.each(listed)("%s sets every variable in its light and its dark block", (id) => {
    const css = schemeCss(id);
    expect(missing(block(css, `.theme-${id}`)), `.theme-${id}`).toEqual([]);
    expect(missing(block(css, `.theme-${id}.dark`)), `.theme-${id}.dark`).toEqual([]);
  });

  it("the default scheme in src/index.css sets every variable too", () => {
    expect(missing(block(indexCss, DEFAULT_LIGHT))).toEqual([]);
    expect(missing(block(indexCss, ".dark"))).toEqual([]);
  });

  /** One place for every scheme: `dark` stays on <html> beside `theme-<id>` (D224). */
  it("draws native checkboxes, selects and scrollbars dark in the dark versions, whatever the scheme", () => {
    const rule = (selector: string) => {
      const start = indexCss.indexOf(`${selector} {`);
      return indexCss.slice(start, indexCss.indexOf("}", start));
    };
    expect(rule(DEFAULT_LIGHT)).toContain("color-scheme: light;");
    expect(rule("\n.dark")).toContain("color-scheme: dark;");
    for (const id of listed) expect(schemeCss(id), id).not.toContain("color-scheme");
  });

  it("the default scheme sets every form token in its light block, none in its dark block", () => {
    expect(formTokensIn(block(indexCss, DEFAULT_LIGHT)).sort()).toEqual([...FORM_TOKENS].sort());
    expect(formTokensIn(block(indexCss, ".dark"))).toEqual([]);
  });

  it.each(listed)("%s sets form tokens (if any) only in its light block", (id) => {
    expect(formTokensIn(block(schemeCss(id), `.theme-${id}.dark`))).toEqual([]);
  });

  /**
   * Tailwind puts the shadow into one box-shadow list with the focus ring; `none` in that list makes the whole
   * declaration invalid, so the ring would vanish too (Nord had `none` in the old app).
   */
  it.each([DEFAULT_SCHEME, ...listed])("%s never sets a shadow to none", (id) => {
    const vars = id === DEFAULT_SCHEME ? block(indexCss, DEFAULT_LIGHT) : block(schemeCss(id), `.theme-${id}`);
    const none = Object.entries(vars ?? {}).filter(([name, value]) => name.startsWith("shadow") && value === "none");
    expect(none).toEqual([]);
  });

  /**
   * `:root` and `.theme-<id>` have the same specificity, and the scheme files load before src/index.css, so a
   * plain `:root` default would win and every scheme's light version would show the default colours (seen in
   * the old app). The default may only target the root with zero specificity.
   */
  it("lets every scheme outrank the default whatever the load order (:root only inside :where())", () => {
    // Exception: the Custom rules (D77) outrank the scheme on purpose, and only apply while Custom is on.
    const custom = (index: number) => /^:root\[data-(font|radius|pills)="/.test(indexCss.slice(index, index + 20));
    const bare = [...indexCss.matchAll(/:root/g)].filter(
      (m) => indexCss.slice(m.index - 7, m.index) !== ":where(" && !custom(m.index),
    );
    expect(bare.map((m) => indexCss.slice(m.index, m.index + 40).split("\n")[0])).toEqual([]);
  });
});

describe("Custom look rules in src/index.css (D77)", () => {
  const rules = [...indexCss.matchAll(/:root\[data-(font|radius|pills)="([\w-]+)"\]\s*\{([^}]*)\}/g)].map((m) => ({
    key: m[1],
    id: m[2],
    body: m[3],
  }));
  const lists = { font: FONT_OPTIONS, radius: RADIUS_OPTIONS, pills: PILLS_OPTIONS };

  it.each(Object.entries(lists))("has one rule for every %s option but the default, and no other", (key, options) => {
    const ids = rules.filter((rule) => rule.key === key).map((rule) => rule.id);
    expect(ids.sort()).toEqual(options.slice(1).map((option) => option.id).sort());
  });

  it("sets only the token of its kind", () => {
    const token = { font: "--font-sans", radius: "--radius", pills: "--radius-pill" } as const;
    for (const rule of rules) {
      expect(rule.body.trim(), `${rule.key}=${rule.id}`).toMatch(new RegExp(`^${token[rule.key as keyof typeof token]}:`));
    }
  });

  it("gives each font option its own font first, as its preview in Settings shows it", () => {
    for (const option of FONT_OPTIONS.slice(1)) {
      const rule = rules.find((r) => r.key === "font" && r.id === option.id);
      expect(rule?.body, option.id).toContain(`--font-sans: ${/\s/.test(option.family ?? "") ? `"${option.family}"` : option.family}`);
    }
  });

  it("gives each corner option the radius its preview shows", () => {
    for (const option of RADIUS_OPTIONS.slice(1)) {
      const rule = rules.find((r) => r.key === "radius" && r.id === option.id);
      expect(rule?.body.trim(), option.id).toBe(`--radius: ${option.value};`);
    }
  });
});
