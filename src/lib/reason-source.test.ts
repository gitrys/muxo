import { describe, expect, it } from "vitest";
import type { ReasonSource } from "@/bindings";
import { profileAnchor, sourceTarget } from "./reason-source";

const ALL: ReasonSource[] = [
  { kind: "profile", index: 1 },
  { kind: "profiles" },
  { kind: "subtitleKeywords" },
  { kind: "forcedByCues" },
  { kind: "languageCorrection" },
  { kind: "languageMapping" },
  { kind: "dubSubtitles" },
  { kind: "subtitleFormats" },
  { kind: "videoName" },
  { kind: "audioNames" },
  { kind: "subtitleNames" },
  { kind: "originalLanguage" },
];

describe("sourceTarget", () => {
  it("opens a profile at its place, named after the profile", () => {
    expect(sourceTarget({ kind: "profile", index: 1 }, "German original")).toEqual({
      kind: "settings",
      page: "profiles",
      anchor: profileAnchor(1),
      label: "Profiles › German original",
    });
    expect(sourceTarget({ kind: "profile", index: 2 }, null)).toMatchObject({ label: "Profiles › Profile 3" });
  });

  it("names page and section of a rule", () => {
    expect(sourceTarget({ kind: "subtitleKeywords" }, null)).toEqual({
      kind: "settings",
      page: "subtitle-kinds",
      anchor: "subtitle-keywords",
      label: "Subtitle kinds › Keywords in the title",
    });
    expect(sourceTarget({ kind: "subtitleFormats" }, null)).toMatchObject({
      page: "duplicates",
      anchor: "subtitle-formats",
    });
  });

  it("leads a mapped code to its table on the language page (D158)", () => {
    expect(sourceTarget({ kind: "languageMapping" }, null)).toEqual({
      kind: "settings",
      page: "language-correction",
      anchor: "language-mappings",
      label: "Language correction › Same language",
    });
  });

  it("sends the original language to the file's dialog, not to the settings", () => {
    expect(sourceTarget({ kind: "originalLanguage" }, null).kind).toBe("originalLanguage");
  });

  it("gives every source its own place", () => {
    const places = ALL.map((source) => {
      const target = sourceTarget(source, null);
      return target.kind === "settings" ? `${target.page}#${target.anchor}` : target.kind;
    });
    expect(new Set(places).size).toBe(ALL.length);
  });
});
