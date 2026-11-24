import { describe, expect, it } from "vitest";
import type { Proposal_Serialize, TrackProposal_Serialize, Track_Serialize } from "@/bindings";
import { changeRows, changesOf, keptPositions } from "./track-changes";

const flags = {
  default: false,
  forced: false,
  enabled: true,
  hearingImpaired: false,
  visualImpaired: false,
  commentary: false,
  original: false,
};

function track(id: number, overrides: Partial<Track_Serialize> = {}): Track_Serialize {
  return {
    id,
    kind: "subtitles",
    codec: "SubRip/SRT",
    language: "ger",
    languageIetf: "de",
    name: "Deutsch",
    channels: null,
    flags,
    cues: 1,
    cuesEstimated: false,
    number: null,
    external: null,
    ...overrides,
  };
}

const same = (value: boolean) => ({ value, reason: null, manual: false });

function proposal(id: number, overrides: Partial<TrackProposal_Serialize> = {}): TrackProposal_Serialize {
  return {
    id,
    keep: true,
    keepReason: "Kept",
    keepManual: false,
    positionManual: false,
    subtitleKind: "full",
    subtitleKindReason: null,
    default: same(false),
    forced: same(false),
    hearingImpaired: same(false),
    commentary: same(false),
    original: same(false),
    enabled: same(true),
    language: { value: "de", inFile: "de", reason: null, manual: false },
    name: { value: "Deutsch", inFile: "Deutsch", reason: null, manual: false },
    codec: "SubRip/SRT",
    channels: null,
    ...overrides,
  };
}

function file(tracks: TrackProposal_Serialize[]): Proposal_Serialize {
  return {
    profile: "Other original",
    profileReason: "",
    originalLanguage: null,
    originalLanguageReason: "",
    editCount: 0,
    warnings: [],
    unknownLanguages: [],
    quickEdit: { changed: 0, blocker: "nothing" },
    tracks,
  };
}

describe("keptPositions", () => {
  it("counts only kept tracks, so removing one moves nothing", () => {
    const p = file([proposal(1), proposal(3), proposal(2, { keep: false })]);
    expect(keptPositions(p).get(3)).toEqual({ inFile: 2, proposed: 2 });
    expect(keptPositions(p).has(2)).toBe(false);
  });

  it("tells a track that moved", () => {
    const p = file([proposal(3), proposal(1)]);
    expect(keptPositions(p).get(3)).toEqual({ inFile: 2, proposed: 1 });
  });
});

describe("changesOf", () => {
  it("is empty for a track the remux writes as it is", () => {
    expect(changesOf(track(1), proposal(1), { inFile: 1, proposed: 1 })).toEqual([]);
  });

  it("names a removed track only once", () => {
    expect(changesOf(track(1), proposal(1, { keep: false, default: same(true) }), undefined)).toEqual(["Removed"]);
  });

  it("lists position, language, name and flags in short", () => {
    const changed = proposal(1, {
      language: { value: "de", inFile: null, reason: "Set by you", manual: true },
      name: { value: null, inFile: "Deutsch", reason: "Set by you", manual: true },
      default: same(true),
      enabled: same(false),
    });
    expect(changesOf(track(1), changed, { inFile: 2, proposed: 1 })).toEqual([
      "Moved 2 → 1",
      "Lang UND → DE",
      "Name “Deutsch” → no title",
      "Default on",
      "Enabled off",
    ]);
  });
});

describe("changeRows", () => {
  it("puts each change beside its reason, without the keep reason's prefix", () => {
    const changed = proposal(1, {
      keepReason: "Kept: slot 1 of English original (Full de)",
      subtitleKindReason: "No forced, SDH or commentary hint",
      language: { value: "de", inFile: null, reason: "Set by you", manual: true },
      name: { value: "Full German", inFile: "Deutsch", reason: 'Template "Full {language}"', manual: false },
      default: { value: true, reason: "First kept subtitle track", manual: false },
    });
    expect(changeRows(track(1), changed, { inFile: 2, proposed: 1 })).toEqual([
      { label: "Kept", changed: false, reason: "Slot 1 of English original (Full de)" },
      { label: "Moved 2 → 1", changed: true, reason: "Order of the rules: kind, slot, channels, format" },
      { label: "Kind Full", changed: false, reason: "No forced, SDH or commentary hint" },
      { label: "Lang UND → DE", changed: true, reason: "Set by you" },
      { label: "Name “Deutsch” → “Full German”", changed: true, reason: 'Template "Full {language}"' },
      { label: "Default on", changed: true, reason: "First kept subtitle track" },
    ]);
  });

  it("keeps a reason whose value stays, marked as unchanged", () => {
    const rows = changeRows(
      track(1, { flags: { ...flags, default: true } }),
      proposal(1, { default: { value: true, reason: "First kept subtitle track", manual: false } }),
      { inFile: 1, proposed: 1 },
    );
    expect(rows).toContainEqual({ label: "Default on", changed: false, reason: "First kept subtitle track" });
    expect(rows.filter((row) => row.changed)).toEqual([]);
  });

  it("gives a move by the user the user as reason", () => {
    const rows = changeRows(track(1), proposal(1, { positionManual: true }), { inFile: 1, proposed: 2 });
    expect(rows).toContainEqual({ label: "Moved 1 → 2", changed: true, reason: "Set by you" });
  });

  it("changes nothing but the removal of a removed track", () => {
    const rows = changeRows(
      track(1),
      proposal(1, {
        keep: false,
        keepReason: "Removed: no slot of English original takes Full de",
        name: { value: "Full German", inFile: "Deutsch", reason: 'Template "Full {language}"', manual: false },
      }),
      undefined,
    );
    expect(rows).toEqual([
      { label: "Removed", changed: true, reason: "No slot of English original takes Full de" },
      { label: "Name “Full German”", changed: false, reason: 'Template "Full {language}"' },
    ]);
  });
});
