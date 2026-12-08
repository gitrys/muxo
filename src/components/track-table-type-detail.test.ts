import { describe, expect, it } from "vitest";
import type { Track_Serialize, TrackProposal_Serialize } from "@/bindings";
import { typeDetail } from "./track-table";

const flags = { default: false, forced: false, enabled: true, hearingImpaired: false, visualImpaired: false, commentary: false, original: false };
function audio(codec: string, audioProfile: string | null): Track_Serialize {
  return {
    id: 2,
    kind: "audio",
    codec,
    language: "en",
    languageIetf: null,
    name: null,
    channels: 6,
    flags,
    cues: null,
    cuesEstimated: false,
    number: 3,
    external: null,
    frameDurationNs: null,
    audioProfile,
  };
}
const unchanged = (value: boolean) => ({ value, reason: null, source: null, manual: false });
const text = (value: string | null) => ({ value, inFile: value, reason: null, source: null, manual: false });
function proposal(codec: string): TrackProposal_Serialize {
  return {
    id: 2,
    keep: true,
    keepReason: "Kept",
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
    name: text(null),
    codec,
    channels: "5.1",
    changes: { removed: false, position: { inFile: 1, proposed: 1 }, moved: false, language: false, name: false, flags: [] },
    movable: { up: false, down: false },
  };
}

describe("typeDetail (D178)", () => {
  it("names mkvmerge's codec and the profile that made it Atmos", () => {
    expect(typeDetail(audio("E-AC-3", "Dolby Digital Plus + Dolby Atmos"), proposal("EAC3 Atmos"))).toBe(
      'EAC3 Atmos (E-AC-3 in the file, profile "Dolby Digital Plus + Dolby Atmos"), 6 channels',
    );
  });

  it("stays as before without a profile", () => {
    expect(typeDetail(audio("E-AC-3", null), proposal("EAC3"))).toBe("EAC3 (E-AC-3 in the file), 6 channels");
    expect(typeDetail(audio("FLAC", null), proposal("FLAC"))).toBe("FLAC, 6 channels");
  });
});
