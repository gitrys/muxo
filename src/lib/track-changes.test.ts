import { describe, expect, it } from "vitest";
import type { TrackChanges_Serialize, TrackProposal_Serialize } from "@/bindings";
import { changeRows, changesOf, kindPillShown } from "./track-changes";

// What changes and where a track stands the backend decides (D89, tests in proposal.rs); these
// tests only check how the lines say it.

const same = (value: boolean) => ({ value, reason: null, source: null, manual: false });

const NO_CHANGES: TrackChanges_Serialize = {
  removed: false,
  position: { inFile: 1, proposed: 1 },
  moved: false,
  language: false,
  name: false,
  flags: [],
};

function proposal(
  id: number,
  overrides: Partial<TrackProposal_Serialize> = {},
  changes: Partial<TrackChanges_Serialize> = {},
): TrackProposal_Serialize {
  return {
    id,
    keep: true,
    keepReason: "Kept",
    keepSource: null,
    keepManual: false,
    positionManual: false,
    subtitleKind: "full",
    subtitleKindReason: null,
    subtitleKindSource: null,
    default: same(false),
    forced: same(false),
    hearingImpaired: same(false),
    commentary: same(false),
    original: same(false),
    enabled: same(true),
    language: { value: "de", inFile: "de", reason: null, source: null, manual: false },
    name: { value: "Deutsch", inFile: "Deutsch", reason: null, source: null, manual: false },
    codec: "SubRip/SRT",
    channels: null,
    changes: { ...NO_CHANGES, ...changes },
    movable: { up: false, down: false },
    ...overrides,
  };
}

const REMOVED: Partial<TrackChanges_Serialize> = { removed: true, position: null };

describe("changesOf", () => {
  it("is empty for a track the remux writes as it is", () => {
    expect(changesOf(proposal(1))).toEqual([]);
  });

  it("names a removed track only once", () => {
    expect(changesOf(proposal(1, { keep: false, default: same(true) }, REMOVED))).toEqual(["Removed"]);
  });

  it("lists position, language, name and flags in short", () => {
    const changed = proposal(
      1,
      {
        language: { value: "de", inFile: null, reason: "Set by you", source: null, manual: true },
        name: { value: null, inFile: "Deutsch", reason: "Set by you", source: null, manual: true },
        default: same(true),
        enabled: same(false),
      },
      { position: { inFile: 2, proposed: 1 }, moved: true, language: true, name: true, flags: ["default", "enabled"] },
    );
    expect(changesOf(changed)).toEqual([
      "Moved 2 → 1",
      "Lang UND → DE",
      "Name “Deutsch” → no title",
      "Default on",
      "Enabled off",
    ]);
  });
});

describe("changeRows", () => {
  const english = { kind: "profile", index: 0 } as const;

  it("puts each change beside its reason and setting, without the keep reason's prefix", () => {
    const changed = proposal(
      1,
      {
        keepReason: "Kept: slot 1 of English original (Full de)",
        keepSource: english,
        subtitleKindReason: "No forced, SDH or commentary hint",
        subtitleKindSource: { kind: "subtitleKeywords" },
        language: { value: "de", inFile: null, reason: "Set by you", source: null, manual: true },
        name: {
          value: "Full German",
          inFile: "Deutsch",
          reason: 'Template "Full {language}"',
          source: { kind: "subtitleNames" },
          manual: false,
        },
        default: { value: true, reason: "First kept subtitle track", source: english, manual: false },
      },
      { position: { inFile: 2, proposed: 1 }, moved: true, language: true, name: true, flags: ["default"] },
    );
    expect(changeRows(changed, 0)).toEqual([
      { label: "Kept", changed: false, reason: "Slot 1 of English original (Full de)", source: english },
      {
        label: "Moved 2 → 1",
        changed: true,
        reason: "Order of the rules: kind, slot, channels, format",
        source: english,
      },
      {
        label: "Kind Full",
        changed: false,
        reason: "No forced, SDH or commentary hint",
        source: { kind: "subtitleKeywords" },
      },
      { label: "Lang UND → DE", changed: true, reason: "Set by you", source: null },
      {
        label: "Name “Deutsch” → “Full German”",
        changed: true,
        reason: 'Template "Full {language}"',
        source: { kind: "subtitleNames" },
      },
      { label: "Default on", changed: true, reason: "First kept subtitle track", source: english },
    ]);
  });

  it("keeps a reason whose value stays, marked as unchanged", () => {
    const rows = changeRows(
      proposal(1, { default: { value: true, reason: "First kept subtitle track", source: null, manual: false } }),
    );
    expect(rows).toContainEqual({ label: "Default on", changed: false, reason: "First kept subtitle track", source: null });
    expect(rows.filter((row) => row.changed)).toEqual([]);
  });

  it("gives a move by the user the user as reason, without a setting", () => {
    const rows = changeRows(
      proposal(1, { positionManual: true }, { position: { inFile: 1, proposed: 2 }, moved: true }),
      0,
    );
    expect(rows).toContainEqual({ label: "Moved 1 → 2", changed: true, reason: "Set by you", source: null });
  });

  it("leaves the order without a setting when no profile applies", () => {
    const rows = changeRows(proposal(1, {}, { position: { inFile: 1, proposed: 2 }, moved: true }), null);
    expect(rows.find((row) => row.label.startsWith("Moved"))?.source).toBeNull();
  });

  it("changes nothing but the removal of a removed track", () => {
    const rows = changeRows(
      proposal(
        1,
        {
          keep: false,
          keepReason: "Removed: no slot of English original takes Full de",
          keepSource: english,
          name: { value: "Full German", inFile: "Deutsch", reason: 'Template "Full {language}"', source: null, manual: false },
        },
        REMOVED,
      ),
    );
    expect(rows).toEqual([
      { label: "Removed", changed: true, reason: "No slot of English original takes Full de", source: english },
      { label: "Name “Full German”", changed: false, reason: 'Template "Full {language}"', source: null },
    ]);
  });
});

describe("kindPillShown (W4, D206)", () => {
  it("leaves out the pill when the title says the kind", () => {
    expect(kindPillShown("forced", "Forced English")).toBe(false);
    expect(kindPillShown("full", "Full English")).toBe(false);
    expect(kindPillShown("sdh", "English SDH")).toBe(false);
    expect(kindPillShown("sdh", "English (HI)")).toBe(false);
    expect(kindPillShown("commentary", "Director's commentary")).toBe(false);
  });

  it("shows it when the title says something else or nothing", () => {
    expect(kindPillShown("forced", "English")).toBe(true);
    expect(kindPillShown("sdh", "Full English")).toBe(true);
    expect(kindPillShown("full", null)).toBe(true);
    // A word that only contains the kind does not count.
    expect(kindPillShown("full", "Fullmetal Alchemist")).toBe(true);
  });
});
