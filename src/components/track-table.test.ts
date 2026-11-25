import { describe, expect, it } from "vitest";
import type { TrackProposal_Serialize } from "@/bindings";
import { carries } from "@/lib/track-flags";
import { hasManual } from "./track-table";

const unchanged = (value: boolean) => ({ value, reason: null, source: null, manual: false });
const byYou = (value: boolean) => ({ value, reason: "Set by you", source: null, manual: true });
const text = (value: string | null) => ({ value, inFile: value, reason: null, source: null, manual: false });

function proposal(overrides: Partial<TrackProposal_Serialize>): TrackProposal_Serialize {
  return {
    id: 4,
    keep: true,
    keepReason: "Kept: slot 1 of English original (Forced en)",
    keepSource: null,
    keepManual: false,
    positionManual: false,
    subtitleKind: null,
    subtitleKindReason: null,
    subtitleKindSource: null,
    default: unchanged(false),
    forced: unchanged(false),
    hearingImpaired: unchanged(false),
    commentary: unchanged(false),
    original: unchanged(false),
    enabled: unchanged(true),
    language: text("en"),
    name: text("English"),
    codec: "SubRip/SRT",
    channels: null,
    changes: { removed: false, position: { inFile: 1, proposed: 1 }, moved: false, language: false, name: false, flags: [] },
    movable: { up: false, down: false },
    ...overrides,
  };
}

describe("hasManual", () => {
  it("tells tracks the user changed from the others", () => {
    expect(hasManual(proposal({}))).toBe(false);
    expect(hasManual(proposal({ keepManual: true }))).toBe(true);
    expect(hasManual(proposal({ original: byYou(true) }))).toBe(true);
    expect(hasManual(proposal({ name: { value: "x", inFile: "y", reason: "Set by you", source: null, manual: true } }))).toBe(true);
  });
});

describe("carries", () => {
  // The list per kind is the backend's (TRACK_FLAGS, D89); this checks the lookup by kind.
  it("looks up the flags of a kind", () => {
    expect(carries("subtitles", "forced")).toBe(true);
    expect(carries("audio", "forced")).toBe(false);
    expect(carries("video", "hearingImpaired")).toBe(false);
    expect(carries("other", "default")).toBe(true);
  });
});
