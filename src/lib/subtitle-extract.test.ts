import { describe, expect, it } from "vitest";
import { JOB_KINDS, type Job_Serialize } from "@/bindings";
import { describeExtractEnded, isActiveExtract } from "./subtitle-extract";

function job(state: Job_Serialize["state"], fields: Partial<Job_Serialize> = {}): Job_Serialize {
  return {
    id: 1,
    kind: JOB_KINDS.subtitleExtract,
    title: "Save subtitle track 3 of Film.mkv",
    subject: "D:\\Film.mkv",
    state,
    progress: null,
    message: null,
    error: null,
    outcome: null,
    ...fields,
  } as Job_Serialize;
}

describe("extraction jobs", () => {
  it("tells running from ended ones", () => {
    expect(isActiveExtract(job("running"))).toBe(true);
    expect(isActiveExtract(job("succeeded"))).toBe(false);
    expect(isActiveExtract({ ...job("running"), kind: JOB_KINDS.remux })).toBe(false);
  });

  it("names the saved file or why there is none", () => {
    const saved = (path: string, added: boolean) => ({ kind: "subtitleSaved", path, added }) as const;
    expect(
      describeExtractEnded(job("succeeded", { message: "D:\\Film.ID3.de.srt", outcome: saved("D:\\Film.ID3.de.srt", false) })),
    ).toEqual({
      text: "Exported Film.ID3.de.srt",
      saved: true,
      reveal: true,
    });
    expect(describeExtractEnded(job("failed", { error: "ffmpeg could not save the subtitle" }))?.text).toBe(
      "Save subtitle track 3 of Film.mkv failed: ffmpeg could not save the subtitle",
    );
    expect(describeExtractEnded(job("running"))).toBeNull();
    // Added as a track: only Muxo's copy, no folder to show (D96).
    expect(
      describeExtractEnded(
        job("succeeded", {
          title: "Add subtitle track 3 of Film.mkv without HI",
          message: "Added Film.ID3.en.no-hi.srt",
          outcome: saved("Film.ID3.en.no-hi.srt", true),
        }),
      ),
    ).toEqual({ text: "Added Film.ID3.en.no-hi.srt as a track", saved: true, reveal: false });
    expect(describeExtractEnded(job("failed", { error: "x" }))?.reveal).toBe(false);
    // D82: what was done comes from the outcome, not from the title or the message.
    expect(
      describeExtractEnded(job("succeeded", { title: "Add …", message: "D:\\x.srt", outcome: saved("D:\\y.no-hi.srt", false) }))
        ?.text,
    ).toBe("Exported y.no-hi.srt");
  });
});
