import { describe, expect, it } from "vitest";
import type { TrackProposal_Serialize } from "@/bindings";
import { revealedStart } from "./linked";

describe("revealedStart", () => {
  const tracks = [
    { id: 1, keep: true },
    { id: 3, keep: false },
  ] as TrackProposal_Serialize[];

  it("opens the row of a kept track and leaves the removed group as set", () => {
    expect(revealedStart(1, tracks)).toEqual({ open: [1], removedHidden: null });
  });

  it("opens the removed group for a removed track", () => {
    expect(revealedStart(3, tracks)).toEqual({ open: [3], removedHidden: false });
  });

  it("opens nothing without a track to come back to", () => {
    expect(revealedStart(null, tracks)).toEqual({ open: [], removedHidden: null });
    expect(revealedStart(9, tracks)).toEqual({ open: [], removedHidden: null });
  });
});
