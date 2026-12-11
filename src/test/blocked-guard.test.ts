import { describe, expect, it } from "vitest";

/**
 * Guard for "blocked with a reason" (style guide §7, D28 addendum; audit 2026-12-11 G5, ta02 F1).
 * A `<Button>` with `disabled` never shows its tooltip (`disabled:pointer-events-none`) and cannot
 * be reached by Tab, so a reason in its `title` is never seen. Such a button takes `blockedProps`
 * instead; `disabled` stays for a state without words (busy, nothing to do yet).
 *
 * A reason is a title that falls back to the usual text (`title={why ?? "…"}`) or that names one
 * of the variables a reason is kept in (`why`, `blocked`, `…Off`, `…Blocked`, `…Problem`).
 */
const SOURCES = import.meta.glob<string>(["../**/*.tsx", "!../**/*.test.tsx", "!../test/**"], {
  query: "?raw",
  import: "default",
  eager: true,
});

/** Each `<Button …>` opening tag of a source, with its line. Braces are counted, so `=>` inside counts not. */
export function buttonTags(source: string): { line: number; tag: string }[] {
  const tags: { line: number; tag: string }[] = [];
  for (const match of source.matchAll(/<Button\b/g)) {
    let depth = 0;
    let end = match.index;
    for (; end < source.length; end++) {
      const c = source[end];
      if (c === "{") depth++;
      else if (c === "}") depth--;
      else if (c === ">" && depth === 0) break;
    }
    tags.push({ line: source.slice(0, match.index).split("\n").length, tag: source.slice(match.index, end + 1) });
  }
  return tags;
}

const REASON = /\?\?|\b(?:why|blocked|\w+Off|\w+Blocked|\w+Problem)\b/;

/** Whether a `<Button>` tag hides a reason behind `disabled`. */
export function hidesReason(tag: string): boolean {
  if (!/\sdisabled(?:=|\s|>)/.test(tag)) return false;
  // A `disabled` that only holds while nothing blocks it is fine: `disabled={why === null && busy}`.
  const disabled = /\sdisabled=\{((?:[^{}]|\{[^{}]*\})*)\}/.exec(tag)?.[1] ?? "";
  if (/=== null &&|=== undefined &&|^!?\w+ === null$/.test(disabled.trim())) return false;
  const title = /\stitle=\{((?:[^{}]|\{[^{}]*\})*)\}/.exec(tag)?.[1];
  return title !== undefined && REASON.test(title);
}

describe("blocked buttons say why (G5)", () => {
  it("catches the patterns it is meant for", () => {
    const caught = [
      `<Button size="sm" disabled={why !== null} title={why ?? "Play"} onClick={play}>`,
      `<Button disabled={playBlocked !== null || busy} title={playBlocked}>`,
      `<Button disabled={clearOff !== null} title={clearOff ?? "Clear"}>`,
    ];
    for (const tag of caught) expect(hidesReason(tag), tag).toBe(true);
    const fine = [
      `<Button disabled={busy} title="Looks up the newest releases">`,
      `<Button {...blockedProps(why, "Play", "Play it", "ghost")} disabled={why === null && busy}>`,
      `<Button title={why ?? "Play"} aria-disabled={why !== null}>`,
      `<Button aria-label="Previous" title="Previous" disabled={previous === null}>`,
    ];
    for (const tag of fine) expect(hidesReason(tag), tag).toBe(false);
  });

  it("finds no `<Button>` that keeps its reason in a title it can never show", () => {
    const found = Object.entries(SOURCES).flatMap(([key, source]) =>
      buttonTags(source)
        .filter(({ tag }) => hidesReason(tag))
        .map(({ line, tag }) => `${key.replace(/^\.\.\//, "src/")}:${line}: ${tag.replace(/\s+/g, " ").slice(0, 120)}`),
    );
    expect(found).toEqual([]);
  });
});
