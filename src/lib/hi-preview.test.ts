import { describe, expect, it } from "vitest";
import type { HiRules_Serialize } from "@/bindings";
import { cueOutcome, ownCues, rulesChanged } from "./hi-preview";

const defaults = {
  betweenSquare: true,
  betweenRound: true,
  betweenCurly: true,
  betweenQuestion: false,
  customPair: false,
  customOpen: "♪",
  customClose: "♪",
  onlySeparateLine: false,
  beforeColon: true,
  colonOnlyUppercase: true,
  colonOnlySeparateLine: false,
  uppercaseLines: false,
  contains: false,
  containsFragments: "♪",
  onlyMusicSymbols: true,
  dropEmptyCues: true,
  dropMusicOnlyCues: true,
} satisfies HiRules_Serialize;

describe("HI preview", () => {
  it("splits the user's text into cues at empty lines", () => {
    expect(ownCues("[noise] Hi.\r\n\r\nJOHN: Hey.\nSecond line.\n\n  \n")).toEqual([
      "[noise] Hi.",
      "JOHN: Hey.\nSecond line.",
    ]);
    expect(ownCues("   ")).toEqual([]);
  });

  it("tells removed, changed and kept cues apart", () => {
    expect(cueOutcome("[noise]", "")).toBe("removed");
    expect(cueOutcome("[noise] Hi.", "Hi.")).toBe("changed");
    expect(cueOutcome("Hi.", "Hi.")).toBe("kept");
  });

  it("knows when the rules differ from the defaults", () => {
    expect(rulesChanged(defaults, defaults)).toBe(false);
    expect(rulesChanged({ ...defaults, betweenQuestion: true }, defaults)).toBe(true);
    expect(rulesChanged({ ...defaults, customOpen: "#" }, defaults)).toBe(true);
    expect(rulesChanged(defaults, null)).toBe(false);
  });
});
