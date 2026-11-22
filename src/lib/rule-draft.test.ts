import { describe, expect, it } from "vitest";
import type { Profile_Serialize, RuleSet_Serialize } from "@/bindings";
import {
  addCode,
  codeOf,
  defaultOf,
  differsFromDefault,
  hasFallback,
  isChanged,
  moveItem,
  newProfile,
  newProfileName,
  removeAt,
  replaceAt,
} from "./rule-draft";

function profile(name: string, originalLanguages: string[] = []): Profile_Serialize {
  return { name, preset: null, originalLanguages, audio: [], subtitles: [] };
}

function rules(profiles: Profile_Serialize[]): RuleSet_Serialize {
  return {
    profiles,
    removeUnlisted: true,
    keywords: { forced: [], sdh: [], commentary: [] },
    forcedByCues: { maxPercent: 20, minReference: 100 },
    naming: {
      video: "fileName",
      audio: "",
      subtitles: { forced: "", full: "", sdh: "", commentary: "" },
      channels: [],
      codecs: [],
    },
    languageCorrections: [],
    subtitleDuplicates: { dubKeywords: [], formatPriority: [], formats: [] },
  };
}

describe("list changes", () => {
  it("moves an item within the list and stops at the edges", () => {
    expect(moveItem(["a", "b", "c"], 1, -1)).toEqual(["b", "a", "c"]);
    expect(moveItem(["a", "b", "c"], 1, 1)).toEqual(["a", "c", "b"]);
    expect(moveItem(["a", "b"], 0, -1)).toEqual(["a", "b"]);
    expect(moveItem(["a", "b"], 1, 1)).toEqual(["a", "b"]);
  });

  it("removes and replaces by index without touching the input", () => {
    const list = ["a", "b", "c"];
    expect(removeAt(list, 1)).toEqual(["a", "c"]);
    expect(replaceAt(list, 2, "x")).toEqual(["a", "b", "x"]);
    expect(list).toEqual(["a", "b", "c"]);
  });
});

describe("codes", () => {
  it("adds a trimmed code once", () => {
    expect(addCode(["en"], " de ")).toEqual(["en", "de"]);
    expect(addCode(["en"], "EN")).toEqual(["en"]);
    expect(addCode(["en"], "  ")).toEqual(["en"]);
  });

  it("tells the original language from a code", () => {
    expect(codeOf("original")).toBeNull();
    expect(codeOf({ code: "de" })).toBe("de");
  });
});

describe("profiles", () => {
  it("names a new profile so it does not clash", () => {
    expect(newProfileName([profile("German original")])).toBe("New profile");
    expect(newProfileName([profile("new profile"), profile("New profile 2")])).toBe("New profile 3");
    expect(newProfile([]).audio).toEqual([{ language: "original", default: true }]);
  });

  it("finds the fallback profile", () => {
    expect(hasFallback(rules([profile("English", ["en"]), profile("Other")]))).toBe(true);
    expect(hasFallback(rules([profile("English", ["en"])]))).toBe(false);
  });

  it("sees a change in any part of the rules", () => {
    const saved = rules([profile("Other")]);
    expect(isChanged(rules([profile("Other")]), saved)).toBe(false);
    expect(isChanged({ ...saved, removeUnlisted: false }, saved)).toBe(true);
    expect(isChanged(rules([profile("Other", ["fr"])]), saved)).toBe(true);
  });
});

describe("defaults of profiles", () => {
  const defaults = rules([
    { ...profile("English original", ["en"]), preset: "english" },
    { ...profile("Other original"), preset: "other" },
  ]);

  it("finds the default by preset, also after a rename", () => {
    const renamed = { ...profile("Englisch", ["en"]), preset: "english" };
    expect(defaultOf(renamed, defaults)?.name).toBe("English original");
    expect(differsFromDefault(renamed, defaults)).toBe(true);
    expect(differsFromDefault({ ...renamed, name: "English original" }, defaults)).toBe(false);
  });

  it("has no default for a profile the user added or before the defaults are loaded", () => {
    expect(defaultOf(profile("Mine"), defaults)).toBeNull();
    expect(differsFromDefault(profile("Mine", ["fr"]), defaults)).toBe(false);
    expect(defaultOf({ ...profile("Other original"), preset: "other" }, null)).toBeNull();
  });
});
