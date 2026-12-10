import { describe, expect, it } from "vitest";
import type { Profile_Serialize, RuleSet_Serialize } from "@/bindings";
import {
  addWords,
  NO_FULL_IN_SLOT_LANGUAGE,
  codeOf,
  conditionCodeOf,
  conditionText,
  defaultOf,
  differsFromDefault,
  digitsOf,
  foldedAfter,
  foldedRenamed,
  hasFallback,
  isChanged,
  isFolded,
  moveItem,
  newAudioCondition,
  newProfile,
  newProfileName,
  newSubtitleCondition,
  newSubtitleSlot,
  nextChannelCount,
  pageChanged,
  profileSummary,
  removeAt,
  replaceAt,
  sharedFormats,
  videoChoiceOf,
  withDefaultSlot,
  withSlotEnabled,
  withSubtitleKind,
} from "./rule-draft";

function profile(name: string, originalLanguages: string[] = []): Profile_Serialize {
  return { name, preset: null, originalLanguages, audio: [], subtitles: [] };
}

function rules(profiles: Profile_Serialize[]): RuleSet_Serialize {
  return {
    profiles,
    unlisted: "remove",
    keywords: { forced: [], sdh: [], commentary: [] },
    forcedByCues: { enabled: true, maxPercent: 20, minReference: 100 },
    naming: {
      video: "fileName",
      audio: "",
      subtitles: { forced: "", full: "", sdh: "", commentary: "" },
      channels: [],
      videoCodecs: [],
      audioCodecs: [],
      regionsOnlyWhenNeeded: true,
      regionsAlways: [],
    },
    languageCorrections: [],
    languageMappings: [],
    subtitleDuplicates: { dubKeywords: [], formats: [] },
    audioFormats: [],
  };
}

describe("subtitle formats", () => {
  it("names formats on several rows with their rows, ignoring case and empty ones", () => {
    const rows: [string, string][] = [
      ["SubRip/SRT", "SRT"],
      ["SubStationAlpha", "ASS"],
      ["HDMV PGS", "PGS"],
      ["ASS", "ass"],
      ["X", ""],
      ["Y", " "],
    ];
    expect(sharedFormats(rows)).toEqual([{ format: "ASS", rows: [2, 4] }]);
    expect(sharedFormats([["SubRip/SRT", "SRT"]])).toEqual([]);
  });
});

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

  it("keeps one default slot: setting one clears the others, clearing it leaves none", () => {
    const slots = [{ default: true }, { default: false }, { default: false }];
    const flags = (list: { default: boolean }[]) => list.map((s) => s.default);
    expect(flags(withDefaultSlot(slots, 2, true))).toEqual([false, false, true]);
    expect(flags(withDefaultSlot(slots, 0, false))).toEqual([false, false, false]);
    expect(flags(withDefaultSlot(slots, 1, false))).toEqual([true, false, false]);
    expect(flags(slots)).toEqual([true, false, false]);
  });

  it("switches a slot off and with it its Default, which stays off when it is on again (D139)", () => {
    const slot = { default: true, enabled: true };
    const off = withSlotEnabled(slot, false);
    expect(off).toEqual({ default: false, enabled: false });
    expect(withSlotEnabled(off, true)).toEqual({ default: false, enabled: true });
    expect(withSlotEnabled({ default: false, enabled: true }, true)).toEqual({ default: false, enabled: true });
    expect(slot).toEqual({ default: true, enabled: true });
  });
});

describe("words and codes", () => {
  it("adds trimmed entries once", () => {
    expect(addWords(["en"], " de ")).toEqual(["en", "de"]);
    expect(addWords(["en"], "EN")).toEqual(["en"]);
    expect(addWords(["en"], "  ")).toEqual(["en"]);
  });

  it("splits pasted lists at commas", () => {
    expect(addWords([], "sdh, cc, hearing impaired")).toEqual(["sdh", "cc", "hearing impaired"]);
    expect(addWords(["cc"], "SDH,,cc , sdh,")).toEqual(["cc", "SDH"]);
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
    expect(newProfile([]).audio).toEqual([
      { language: "original", default: true, conditions: [], enabled: true, bestOnly: false },
    ]);
  });

  it("finds the fallback profile", () => {
    expect(hasFallback(rules([profile("English", ["en"]), profile("Other")]))).toBe(true);
    expect(hasFallback(rules([profile("English", ["en"])]))).toBe(false);
  });

  it("sees a change in any part of the rules", () => {
    const saved = rules([profile("Other")]);
    expect(isChanged(rules([profile("Other")]), saved)).toBe(false);
    expect(isChanged({ ...saved, unlisted: "keep" }, saved)).toBe(true);
    expect(isChanged(rules([profile("Other", ["fr"])]), saved)).toBe(true);
  });
});

describe("folded profiles", () => {
  const listed = [profile("English original"), profile(" Anime "), profile("Other")];

  it("finds a folded profile by its name, ignoring case and spaces, never an unnamed one", () => {
    expect(isFolded(["english ORIGINAL"], " English original ")).toBe(true);
    expect(isFolded(["Anime"], "Other")).toBe(false);
    expect(isFolded([""], " ")).toBe(false);
  });

  it("folds and opens one profile and drops names no profile has any more", () => {
    expect(foldedAfter(["Gone", "Other"], listed, "anime", true)).toEqual(["Anime", "Other"]);
    expect(foldedAfter(["Anime", "Other"], listed, "Other", false)).toEqual(["Anime"]);
  });

  it("keeps a folded profile folded when it is renamed", () => {
    expect(foldedRenamed(["Anime"], "Anime", "Anime 2")).toEqual(["Anime 2"]);
    expect(foldedRenamed(["Anime"], "Other", "Others")).toEqual(["Anime"]);
    expect(foldedRenamed(["Anime"], "Anime", " ")).toEqual([]);
  });

  it("sums a profile up in one line, its default slots marked", () => {
    const english: Profile_Serialize = {
      ...profile("English original", ["en"]),
      audio: [
        { language: { code: "en" }, default: true, conditions: [], enabled: true, bestOnly: false },
        { language: "original", default: false, conditions: [], enabled: true, bestOnly: false },
      ],
      subtitles: [
        { language: { code: "en" }, kind: "forced", default: true, conditions: [], enabled: true },
        { language: { code: "de" }, kind: "full", default: false, conditions: [], enabled: true },
      ],
    };
    expect(profileSummary(english)).toBe(
      "en · Audio: en (default), Original · 2 subtitle slots, default en Forced",
    );
    expect(profileSummary(profile("Other"))).toBe("All other languages · No audio slot · No subtitle slots");
  });

  it("marks switched-off slots in the summary (D139)", () => {
    const slot = { conditions: [], enabled: true };
    const english: Profile_Serialize = {
      ...profile("English original", ["en"]),
      audio: [
        { ...slot, language: { code: "en" }, default: true, bestOnly: false },
        { ...slot, language: { code: "de" }, default: false, enabled: false, bestOnly: false },
      ],
      subtitles: [
        { ...slot, language: { code: "en" }, kind: "forced", default: true },
        { ...slot, language: { code: "de" }, kind: "full", default: false, enabled: false },
        { ...slot, language: { code: "en" }, kind: "full", default: false, enabled: false },
      ],
    };
    expect(profileSummary(english)).toBe(
      "en · Audio: en (default), de (off) · 3 subtitle slots (2 off), default en Forced",
    );
  });
});

describe("subtitle slot kinds", () => {
  it("adds no Full in the same language when a slot becomes SDH, once, and keeps conditions", () => {
    const full = newSubtitleSlot();
    expect(full.conditions).toEqual([]);
    const sdh = withSubtitleKind(full, "sdh");
    expect(sdh).toEqual({ ...full, kind: "sdh", conditions: [NO_FULL_IN_SLOT_LANGUAGE] });
    // Leaving SDH keeps the conditions; coming back does not add a second one.
    const forced = withSubtitleKind(sdh, "forced");
    expect(forced).toEqual({ ...full, kind: "forced", conditions: [NO_FULL_IN_SLOT_LANGUAGE] });
    expect(withSubtitleKind(forced, "sdh").conditions).toEqual([NO_FULL_IN_SLOT_LANGUAGE]);
    // Another kind does not add it.
    expect(withSubtitleKind(full, "commentary").conditions).toEqual([]);
  });
});

describe("slot conditions", () => {
  it("say in a few words what they wait for", () => {
    expect(conditionText({ language: { code: "de" } }, { code: "en" })).toBe("no de");
    expect(conditionText({ language: { code: "de" }, kind: "fullOrSdh" }, { code: "en" })).toBe("no de Full/SDH");
    expect(conditionText(NO_FULL_IN_SLOT_LANGUAGE, { code: "en" })).toBe("no en Full");
    expect(conditionText(NO_FULL_IN_SLOT_LANGUAGE, "original")).toBe("no original Full");
    expect(conditionText({ language: "original", kind: "forced" }, { code: "en" })).toBe("no original Forced");
    expect(conditionText(newSubtitleCondition(), { code: "en" })).toBe("no ? Full/SDH");
    expect(newAudioCondition()).toEqual({ language: { code: "" } });
  });

  it("have a code only when they name one", () => {
    expect(conditionCodeOf({ code: "de" })).toBe("de");
    expect(conditionCodeOf("slot")).toBeNull();
    expect(conditionCodeOf("original")).toBeNull();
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

describe("settings pages", () => {
  it("marks only the page whose part of the rules changed", () => {
    const saved = rules([profile("Other")]);
    const keywords = { ...saved, keywords: { ...saved.keywords, sdh: ["cc"] } };
    expect(pageChanged("subtitle-kinds", keywords, saved)).toBe(true);
    expect(pageChanged("profiles", keywords, saved)).toBe(false);
    const cues = { ...saved, forcedByCues: { enabled: true, maxPercent: 30, minReference: 100 } };
    expect(pageChanged("subtitle-kinds", cues, saved)).toBe(true);
    const corrections = { ...saved, languageCorrections: [{ language: "en", keywords: ["eng"] }] };
    expect(pageChanged("language-correction", corrections, saved)).toBe(true);
    expect(pageChanged("duplicates", corrections, saved)).toBe(false);
    // The codes that count as another language share the page (D158).
    const mappings = { ...saved, languageMappings: [{ language: "no", codes: ["nb"] }] };
    expect(pageChanged("language-correction", mappings, saved)).toBe(true);
    expect(pageChanged("profiles", mappings, saved)).toBe(false);
    const removed = { ...saved, unlisted: "keep" as const };
    expect(pageChanged("profiles", removed, saved)).toBe(true);
    // The audio formats for Best only share the page (D184).
    const audio = { ...saved, audioFormats: ["AC-3"] };
    expect(pageChanged("duplicates", audio, saved)).toBe(true);
    expect(pageChanged("profiles", audio, saved)).toBe(false);
  });
});

describe("number fields", () => {
  it("keeps digits only and is empty while nothing is typed", () => {
    expect(digitsOf("20")).toBe(20);
    expect(digitsOf(" 2a0 %")).toBe(20);
    expect(digitsOf("")).toBeNull();
    expect(digitsOf("abc")).toBeNull();
    expect(digitsOf("007")).toBe(7);
  });
});

describe("track names", () => {
  it("tells the video choice from the stored naming", () => {
    expect(videoChoiceOf("fileName")).toBe("fileName");
    expect(videoChoiceOf("keep")).toBe("keep");
    expect(videoChoiceOf({ template: "{language}" })).toBe("template");
  });

  it("offers the next free channel count for a new row", () => {
    expect(nextChannelCount([])).toBe(1);
    expect(nextChannelCount([[2, "2.0"], [6, "5.1"], [12, "7.1.4"]])).toBe(13);
  });

  it("marks the track names page when the naming changed", () => {
    const saved = rules([profile("Other")]);
    const changed = { ...saved, naming: { ...saved.naming, audio: "{language}" } };
    expect(pageChanged("track-names", changed, saved)).toBe(true);
    expect(pageChanged("duplicates", changed, saved)).toBe(false);
  });
});
