import { describe, expect, it } from "vitest";
import type { SeenValue } from "@/bindings";
import { newUnnamedText, unnamedChannels, unnamedCodecs } from "./seen-values";

const seen: SeenValue[] = [
  { kind: "channels", trackKind: "audio", value: "2", files: 4 },
  { kind: "channels", trackKind: "audio", value: "14", files: 5 },
  { kind: "codec", trackKind: "audio", value: "AC-3", files: 3 },
  { kind: "codec", trackKind: "audio", value: "E-AC-3 JOC", files: 2 },
  { kind: "codec", trackKind: "video", value: "HEVC/H.265/MPEG-H", files: 6 },
  { kind: "codec", trackKind: "subtitles", value: "SubRip/SRT", files: 7 },
  { kind: "codec", trackKind: "subtitles", value: "WebVTT", files: 1 },
];

describe("seen values without a name", () => {
  it("lists channel counts without a row, with their files", () => {
    expect(unnamedChannels(seen, [[2, "2.0"]])).toEqual([{ value: "14", label: "14 channels", files: 5 }]);
  });

  it("lists codecs of the given kinds without a row, ignoring case", () => {
    expect(unnamedCodecs(seen, [["ac-3", "AC3"]], ["audio", "video"]).map((u) => u.label)).toEqual([
      "E-AC-3 JOC · audio",
      "HEVC/H.265/MPEG-H · video",
    ]);
    expect(unnamedCodecs(seen, [["SubRip/SRT", "SRT"]], ["subtitles"])).toEqual([
      { value: "WebVTT", label: "WebVTT · subtitles", files: 1 },
    ]);
  });

  it("names the new values in one notice", () => {
    expect(
      newUnnamedText([
        { kind: "channels", trackKind: "audio", value: "14", files: 1 },
        { kind: "codec", trackKind: "subtitles", value: "WebVTT", files: 1 },
      ]),
    ).toBe("New in the analysed files: channel count 14 without a channel name; subtitle codec WebVTT without a format.");
    expect(newUnnamedText([])).toBeNull();
  });
});
