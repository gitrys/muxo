import { describe, expect, it } from "vitest";
import type { TrackProposal_Serialize } from "@/bindings";
import { reasons } from "./track-table";

const unchanged = (value: boolean) => ({ value, reason: null });

function proposal(overrides: Partial<TrackProposal_Serialize>): TrackProposal_Serialize {
  return {
    id: 4,
    keep: true,
    keepReason: "Kept: slot 1 of English original (Forced en)",
    subtitleKind: null,
    subtitleKindReason: null,
    default: unchanged(false),
    forced: unchanged(false),
    hearingImpaired: unchanged(false),
    commentary: unchanged(false),
    original: unchanged(false),
    ...overrides,
  };
}

describe("reasons", () => {
  it("lists the keep reason, the kind and every flag with a reason", () => {
    expect(
      reasons(
        proposal({
          subtitleKind: "forced",
          subtitleKindReason: "Title contains \"forced\"",
          default: { value: true, reason: "First kept subtitle track on a default slot" },
          forced: { value: true, reason: "Title contains \"forced\"" },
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
      reasons(proposal({ default: { value: false, reason: "Track 2 is the default audio track" } })),
    ).toEqual(["Kept: slot 1 of English original (Forced en)", "Default off: Track 2 is the default audio track"]);
  });
});
