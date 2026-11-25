import { describe, expect, it } from "vitest";
import type { TrackProposal_Serialize } from "@/bindings";
import { revealedStart } from "./linked";

describe("revealedStart", () => {
  const tracks = [
    { id: 1, keep: true },
    { id: 3, keep: false },
  ] as TrackProposal_Serialize[];

  describe("back from a link (row opens)", () => {
    it("opens the row of a kept track and leaves the removed group as set", () => {
      expect(revealedStart({ trackId: 1, openRow: true }, tracks)).toEqual({ open: [1], removedHidden: null });
    });

    it("opens the removed group for a removed track", () => {
      expect(revealedStart({ trackId: 3, openRow: true }, tracks)).toEqual({ open: [3], removedHidden: false });
    });
  });

  describe("Show in Main (row stays closed)", () => {
    it("shows a kept track without opening its row", () => {
      expect(revealedStart({ trackId: 1, openRow: false }, tracks)).toEqual({ open: [], removedHidden: null });
    });

    it("still opens the removed group, else a removed track could not be seen", () => {
      expect(revealedStart({ trackId: 3, openRow: false }, tracks)).toEqual({ open: [], removedHidden: false });
    });
  });

  it("opens nothing without a track to show", () => {
    expect(revealedStart(null, tracks)).toEqual({ open: [], removedHidden: null });
    expect(revealedStart({ trackId: 9, openRow: true }, tracks)).toEqual({ open: [], removedHidden: null });
  });
});
