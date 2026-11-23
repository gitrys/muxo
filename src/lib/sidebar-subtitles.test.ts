import { describe, expect, it } from "vitest";
import { openFileProblem, orderedTargets, subtitleChips } from "./sidebar-subtitles";

const tags = (language: string, forced = false, hearingImpaired = false, commentary = false) => ({
  language,
  forced,
  hearingImpaired,
  commentary,
});

describe("subtitleChips", () => {
  it("shows language and flags, at most three, the rest hidden", () => {
    expect(subtitleChips(tags("en", true))).toEqual({ shown: ["EN", "forced"], hidden: [] });
    expect(subtitleChips(tags("de", true, true, true))).toEqual({ shown: ["DE", "forced", "HI"], hidden: ["comm."] });
    expect(subtitleChips(tags("", false, true))).toEqual({ shown: ["HI"], hidden: [] });
    expect(subtitleChips(null)).toEqual({ shown: [], hidden: [] });
  });
});

const a = { path: "/a.mkv", name: "a.mkv", locked: false };
const b = { path: "/b.mkv", name: "b.mkv", locked: true };
const c = { path: "/c.mkv", name: "c.mkv", locked: false };

describe("orderedTargets", () => {
  it("puts the suggested file first and keeps the rest in order", () => {
    expect(orderedTargets([a, b, c], "/c.mkv")).toEqual([c, a, b]);
    expect(orderedTargets([a, b, c], undefined)).toEqual([a, b, c]);
    expect(orderedTargets([a, b], "/gone.mkv")).toEqual([a, b]);
  });
});

describe("openFileProblem", () => {
  it("needs one open file that is not in a remux", () => {
    expect(openFileProblem("/a.mkv", [a, b])).toBeNull();
    expect(openFileProblem(null, [a, b])).toMatch(/Open a file/);
    expect(openFileProblem("/b.mkv", [a, b])).toMatch(/b\.mkv waits for or is in a remux/);
  });
});
