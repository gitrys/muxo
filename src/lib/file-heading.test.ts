import { describe, expect, it } from "vitest";
import type { LibraryFile_Serialize, TrackKind, TrackProposal_Serialize, Track_Serialize } from "@/bindings";
import { countsLabel, keptTracks } from "./file-heading";

function track(id: number, kind: TrackKind): Track_Serialize {
  return { id, kind, codec: "x" } as Track_Serialize;
}

function proposed(id: number, keep: boolean, codec = ""): TrackProposal_Serialize {
  return { id, keep, codec } as TrackProposal_Serialize;
}

function ready(tracks: Track_Serialize[], proposal: TrackProposal_Serialize[]): LibraryFile_Serialize {
  return {
    status: { status: "ready", tracks, proposal: { tracks: proposal } },
  } as LibraryFile_Serialize;
}

describe("keptTracks", () => {
  it("counts only the kept tracks by kind and takes the first kept video's format", () => {
    const file = ready(
      [track(0, "video"), track(1, "audio"), track(2, "audio"), track(3, "subtitles"), track(4, "subtitles")],
      [proposed(0, true, "HEVC"), proposed(1, true), proposed(2, false), proposed(3, true), proposed(4, true)],
    );
    expect(keptTracks(file)).toEqual({ videoFormat: "HEVC", audio: 1, subtitles: 2 });
  });

  it("has nothing to tell before the analysis or without a video format", () => {
    expect(keptTracks({ status: { status: "pending" } } as LibraryFile_Serialize)).toBeNull();
    expect(keptTracks(ready([track(0, "video")], [proposed(0, true, "")]))?.videoFormat).toBeNull();
  });
});

describe("countsLabel", () => {
  it("writes one subtitle without the s", () => {
    expect(countsLabel({ videoFormat: null, audio: 1, subtitles: 1 })).toBe("1 audio · 1 subtitle");
    expect(countsLabel({ videoFormat: null, audio: 2, subtitles: 0 })).toBe("2 audio · 0 subtitles");
  });
});
