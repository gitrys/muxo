import { render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import type { Decision_Serialize, Track_Serialize, TrackProposal_Serialize } from "@/bindings";
import { TrackTable } from "./track-table";

const decision = (value: boolean, manual = false): Decision_Serialize => ({ value, reason: null, source: null, manual });
const text = (value: string) => ({ value, inFile: value, reason: null, source: null, manual: false });

function track(id: number): Track_Serialize {
  return {
    id,
    kind: "subtitles",
    codec: "SubRip/SRT",
    language: "en",
    languageIetf: null,
    name: "English",
    channels: null,
    flags: { default: true, forced: false, enabled: true, hearingImpaired: false, visualImpaired: false, commentary: false, original: false },
    cues: 400,
    cuesEstimated: false,
    number: id + 1,
    external: null,
    frameDurationNs: null,
    audioProfile: null,
  };
}

function proposal(id: number, keep: boolean, forcedByUser = false): TrackProposal_Serialize {
  return {
    id,
    keep,
    keepReason: "",
    keepSource: null,
    keepManual: false,
    positionManual: false,
    subtitleKind: "full",
    subtitleKindReason: null,
    subtitleKindSource: null,
    default: decision(true),
    forced: decision(forcedByUser, forcedByUser),
    hearingImpaired: decision(false),
    commentary: decision(false),
    original: decision(false),
    enabled: decision(true),
    language: text("en"),
    name: text("English"),
    codec: "SRT",
    channels: null,
    changes: { removed: !keep, position: null, moved: false, language: false, name: false, flags: [] },
    movable: { up: false, down: false },
  };
}

function renderTable(flagStyle: "letters" | "words") {
  render(
    <TrackTable
      fileName="Film.mkv"
      tracks={[track(1), track(2)]}
      proposal={{
        profile: null,
        profileIndex: null,
        profileReason: "",
        originalLanguage: null,
        originalLanguageReason: "",
        editCount: 0,
        warnings: [],
        unknownLanguages: [],
        maybeOriginal: [],
        quickEdit: { changed: 0, blocker: null },
        tracks: [proposal(1, true), proposal(2, false, true)],
      }}
      subtitleChecks={[]}
      flagStyle={flagStyle}
      onChange={() => Promise.resolve(null)}
      onRevert={vi.fn()}
      onMove={vi.fn()}
      onExtract={vi.fn()}
      onViewCues={vi.fn()}
      onCompareCues={vi.fn()}
    />,
  );
}

/** Whether the flag or what it holds is drawn in the accent colour; the dot "set by you" beside it does not count. */
const accent = (flag: HTMLElement) =>
  /\b(border|text|bg)-primary/.test([flag, ...flag.children].filter((e) => !e.classList.contains("absolute")).map((e) => e.getAttribute("class")).join(" "));

describe("flags of a removed track (D97 addendum, D224)", () => {
  it.each(["letters", "words"] as const)("are on without the accent colour of a kept track (%s)", (style) => {
    renderTable(style);
    const kept = screen.getByRole("button", { name: /^Default track, track 1/ });
    const removed = screen.getByRole("button", { name: /^Default track, track 2/ });
    expect(removed.getAttribute("aria-pressed")).toBe("true");
    expect(accent(kept)).toBe(true);
    expect(accent(removed)).toBe(false);
    expect(accent(screen.getByRole("checkbox", { name: /^Forced display, track 2/ }))).toBe(false);
  });

  it("say whether the file or the user set them", () => {
    renderTable("letters");
    expect(screen.getByRole("button", { name: /^Default track, track 2/ }).title).toMatch(/^Default track: on in the file\. The track is removed/);
    expect(screen.getByRole("checkbox", { name: /^Forced display, track 2/ }).title).toMatch(/^Forced display: on, set by you\. The track is removed/);
    expect(screen.getByRole("button", { name: /^Default track, track 1/ }).title).toBe("Default track: on");
  });
});
