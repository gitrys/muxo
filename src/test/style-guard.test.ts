import { describe, expect, it } from "vitest";

/**
 * Guard for the style guide (docs/style-guide.md, sections 4, 5, 9, 11.1; audit 2026-12-11 ta05 D6/D13).
 * Reads every source file of the interface as text and looks for classes the guide forbids. Comments are
 * left out, so a note like "`outline-none` became `outline-hidden`" does not count.
 */
const SOURCES = import.meta.glob<string>(["../**/*.{ts,tsx}", "!../**/*.test.{ts,tsx}", "!../bindings.ts", "!../test/**"], {
  query: "?raw",
  import: "default",
  eager: true,
});

/** The code lines of a file with their numbers, without comment lines. */
function codeLines(source: string): [number, string][] {
  return source
    .split(/\r?\n/)
    .map((line, i): [number, string] => [i + 1, line])
    .filter(([, line]) => !/^\s*(\/\/|\/\*|\*)/.test(line))
    .map(([n, line]): [number, string] => [n, line.replace(/\s\/\/\s.*$/, "")]);
}

const files = Object.entries(SOURCES).map(([key, source]) => ({
  file: key.replace(/^\.\.\//, "src/"),
  lines: codeLines(source),
}));

/**
 * The source without any comment, line breaks kept: notes like "(D157)" belong in comments, also those that
 * run over several lines in JSX.
 */
function withoutComments(source: string): string {
  return source.replace(/\/\*[\s\S]*?\*\//g, (comment) => comment.replace(/[^\n]/g, "")).replace(/(^|\s)\/\/.*$/gm, "$1");
}

/** A number of docs/decisions.md, which means nothing to the user. */
const DECISION_NUMBER = /\bD\d{1,3}\b/;

const PALETTE =
  "slate|gray|zinc|neutral|stone|red|orange|amber|yellow|lime|green|emerald|teal|cyan|sky|blue|indigo|violet|purple|fuchsia|pink|rose";
const UTILITY = "text|bg|border|ring|fill|stroke|from|to|via|outline|decoration|divide|placeholder|caret|shadow";

/** A rule: the forbidden pattern and the files where the guide allows it (section 10). */
const RULES: { name: string; pattern: RegExp; allowed?: Record<string, RegExp> }[] = [
  { name: "fixed Tailwind colour (9.1)", pattern: new RegExp(`\\b(?:${UTILITY})-(?:${PALETTE})-\\d{2,3}\\b`) },
  {
    name: "white or black instead of a token (9.1)",
    pattern: /\b(?:text|bg|border)-(?:white|black)\b/,
    // The dimmed backdrop of a dialog is the one colour without a token (style guide 2.3, 10).
    allowed: { "src/components/ui/dialog.tsx": /\bbg-black\/(?:50|60)\b/ },
  },
  { name: "free font size (9.2)", pattern: /\btext-\[\d/ },
  { name: "font size off the scale (4.1)", pattern: /\btext-(?:lg|[2-9]xl)\b/ },
  { name: "colour value in a class (9.3)", pattern: /-\[[^\]]*(?:#[0-9a-fA-F]{3,8}|hsl\(|rgb\()/ },
  { name: "fixed radius (9.4)", pattern: /\brounded(?:-[a-z]{1,2})?-(?:\[(?!inherit\])[^\]]+\]|2xl|3xl)/ },
  { name: "bare `rounded` (5)", pattern: /(?<=["'` ])rounded(?=["'` ])/ },
  { name: "`outline-none` (11.1)", pattern: /\boutline-none\b/ },
  { name: "pixel value for spacing (5)", pattern: /(?<![\w-])-?(?:p[xytrbl]?|m[xytrbl]?|gap(?:-[xy])?|space-[xy])-\[\d[\d.]*px\]/ },
  // One focus style (audit 2026-12-11 ta04 A1): the full ring of lib/focus.ts, not the pale 50 % one.
  { name: "pale focus ring (ta04 A1)", pattern: /\bring-ring\/\d+|\bring-\[3px\]/ },
  // Coloured text on its own tint above 15 % falls below 4.5:1 (style guide 2.2; ta05 D7, G24).
  {
    name: "coloured text on a tint above 15 % (2.2)",
    pattern:
      /(?<![\w:])bg-(success|warning|destructive|primary)\/(?:[2-9]\d)\b(?=[^"'`]*(?<![\w:])text-\1\b)|(?<![\w:])text-(success|warning|destructive|primary)\b(?=[^"'`]*(?<![\w:])bg-\2\/[2-9]\d\b)/,
  },
];

/**
 * `rounded-full` only for shapes that stay round (style guide 9.5, 10): status dots, radio buttons,
 * scroll bars, the selection bar. A ratchet: each file may keep the number it has; a new one fails.
 * Lower a number when a file needs fewer; never raise it for a chip, pill, bar or switch (`rounded-pill`).
 */
const ROUNDED_FULL: Record<string, number> = {
  "src/components/activity-center.tsx": 2,
  "src/components/app-tabs.tsx": 1,
  "src/components/bulk-editor.tsx": 3,
  "src/components/folder-sidebar/folder-entry-row.tsx": 1,
  "src/components/server-menu.tsx": 2,
  "src/components/settings/servers-settings.tsx": 1,
  "src/components/settings/settings-form.tsx": 1,
  "src/lib/selection-styles.ts": 1,
  "src/components/settings/settings-view.tsx": 1,
  "src/components/subtitles/subtitles-view.tsx": 1,
  "src/components/track-table.tsx": 8,
};

/** One line each rule must catch, so a broken pattern cannot pass silently. */
const CAUGHT: Record<string, string> = {
  "fixed Tailwind colour (9.1)": `className="text-orange-600"`,
  "coloured text on a tint above 15 % (2.2)": `kept: "border-success/50 bg-success/20 text-success",`,
  "white or black instead of a token (9.1)": `className="bg-white p-2"`,
  "free font size (9.2)": `className="text-[11.5px]"`,
  "font size off the scale (4.1)": `className="text-lg font-bold"`,
  "colour value in a class (9.3)": `className="shadow-[inset_2px_0_0_hsl(var(--primary))]"`,
  "fixed radius (9.4)": `className="rounded-t-[6px]"`,
  "bare `rounded` (5)": `className="w-8 rounded px-1"`,
  "`outline-none` (11.1)": `className="outline-none"`,
  "pixel value for spacing (5)": `className="px-[7px]"`,
  "pale focus ring (ta04 A1)": `className="focus-visible:ring-ring/50 focus-visible:ring-[3px]"`,
};

describe("style guard", () => {
  it.each(RULES)("catches $name", ({ name, pattern }) => {
    expect(pattern.test(CAUGHT[name] ?? "")).toBe(true);
  });

  it("leaves allowed classes alone", () => {
    const allowed = [`className="rounded-sm rounded-[inherit] rounded-pill"`, `rounded: [{ rounded: ["pill"] }]`, `className="text-xl text-2xs"`];
    for (const line of allowed) expect(RULES.filter((rule) => rule.pattern.test(line)).map((r) => r.name)).toEqual([]);
  });

  it("finds the source files", () => {
    expect(files.length).toBeGreaterThan(100);
    expect(files.some((f) => f.file === "src/components/ui/button.tsx")).toBe(true);
  });

  it.each(RULES)("no $name", ({ pattern, allowed }) => {
    const hits = files.flatMap(({ file, lines }) =>
      lines
        .filter(([, line]) => {
          const ok = allowed?.[file];
          return pattern.test(ok === undefined ? line : line.replace(new RegExp(ok, "g"), ""));
        })
        .map(([n, line]) => `${file}:${n}: ${line.trim()}`),
    );
    expect(hits).toEqual([]);
  });

  it("tells a decision number in a text from one in a comment", () => {
    const source = ['/** Rows (D157),', ' * D42. */', '{/* one', '  two (D74). */}', 'const a = 1; // D20', 'title="Another speed (D174)"'].join("\n");
    const hits = withoutComments(source).split("\n").flatMap((line, i) => (DECISION_NUMBER.test(line) ? [i + 1] : []));
    expect(hits).toEqual([6]);
  });

  it("shows no decision number in the window (D225)", () => {
    const hits = Object.entries(SOURCES).flatMap(([file, source]) =>
      withoutComments(source)
        .split("\n")
        .flatMap((line, i) => (DECISION_NUMBER.test(line) ? [`${file}:${i + 1}: ${line.trim()}`] : [])),
    );
    expect(hits).toEqual([]);
  });

  it("uses `rounded-full` no more often than the ratchet allows", () => {
    const counts = Object.fromEntries(
      files
        .map(({ file, lines }) => [file, lines.reduce((sum, [, line]) => sum + (line.match(/\brounded-full\b/g)?.length ?? 0), 0)] as const)
        .filter(([, count]) => count > 0),
    );
    const over = Object.entries(counts).filter(([file, count]) => count > (ROUNDED_FULL[file] ?? 0));
    expect(over).toEqual([]);
  });
});
