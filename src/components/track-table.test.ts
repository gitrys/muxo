import { describe, expect, it } from "vitest";
import type { TrackProposal_Serialize } from "@/bindings";
import { flagsFor, hasManual, reasons } from "./track-table";

const unchanged = (value: boolean) => ({ value, reason: null, manual: false });
const byYou = (value: boolean) => ({ value, reason: "Set by you", manual: true });

function proposal(overrides: Partial<TrackProposal_Serialize>): TrackProposal_Serialize {
  return {
    id: 4,
    keep: true,
    keepReason: "Kept: slot 1 of English original (Forced en)",
    keepManual: false,
    subtitleKind: null,
    subtitleKindReason: null,
    default: unchanged(false),
    forced: unchanged(false),
    hearingImpaired: unchanged(false),
    commentary: unchanged(false),
    original: unchanged(false),
    enabled: unchanged(true),
    ...overrides,
  };
}

describe("reasons", () => {
  it("lists the keep reason, the kind and every flag with a reason", () => {
    expect(
      reasons(
        proposal({
          subtitleKind: "forced",
          subtitleKindReason: 'Title contains "forced"',
          default: { value: true, reason: "First kept subtitle track on a default slot", manual: false },
          forced: { value: true, reason: 'Title contains "forced"', manual: false },
        }),
      ),
    ).toEqual([
      "Kept: slot 1 of English original (Forced en)",
      'Kind Forced: Title contains "forced"',
      "Default on: First kept subtitle track on a default slot",
      'Forced on: Title contains "forced"',
    ]);
  });

  it("names cleared flags as off and leaves out flags without a reason", () => {
    expect(
      reasons(
        proposal({ default: { value: false, reason: "Track 2 is the default audio track", manual: false } }),
      ),
    ).toEqual(["Kept: slot 1 of English original (Forced en)", "Default off: Track 2 is the default audio track"]);
  });

  it("names what the user set", () => {
    expect(reasons(proposal({ keepReason: "Kept: set by you", keepManual: true, enabled: byYou(false) }))).toEqual([
      "Kept: set by you",
      "Enabled off: Set by you",
    ]);
  });
});

describe("flagsFor", () => {
  it("offers only the flags a kind of track can carry", () => {
    expect(flagsFor("video")).toEqual(["default", "original", "enabled"]);
    expect(flagsFor("audio")).toEqual(["default", "hearingImpaired", "commentary", "original", "enabled"]);
    expect(flagsFor("subtitles")).toContain("forced");
    expect(flagsFor("other")).toEqual([]);
  });
});

describe("hasManual", () => {
  it("tells tracks the user changed from the others", () => {
    expect(hasManual(proposal({}))).toBe(false);
    expect(hasManual(proposal({ keepManual: true }))).toBe(true);
    expect(hasManual(proposal({ original: byYou(true) }))).toBe(true);
  });
});
