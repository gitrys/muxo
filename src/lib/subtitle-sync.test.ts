import { describe, expect, it } from "vitest";
import { JOB_KINDS, type Job_Serialize, type LibraryFile_Serialize } from "@/bindings";
import { audioChoices, defaultAudio, describeSyncEnded, isActiveSync } from "./subtitle-sync";

function file(): LibraryFile_Serialize {
  const audio = (id: number, language: string, codec: string) => ({ id, kind: "audio", language, external: null, codec });
  const proposed = (id: number, keep: boolean, language: string, codec: string, channels: string | null) => ({
    id,
    keep,
    codec,
    channels,
    language: { value: language },
  });
  return {
    path: "/f.mkv",
    status: {
      status: "ready",
      tracks: [
        { id: 0, kind: "video", external: null },
        audio(1, "eng", "AC-3"),
        audio(2, "ger", "AAC"),
        { id: 1000, kind: "subtitles", external: { path: "/copy.srt" } },
      ],
      // The rules keep German first and remove English.
      proposal: {
        tracks: [
          { id: 0, keep: true, codec: "AVC", channels: null, language: { value: null } },
          proposed(2, true, "de", "AAC", "2.0"),
          proposed(1, false, "en", "AC3", "5.1"),
          { id: 1000, keep: true, codec: "SRT", channels: null, language: { value: "en" } },
        ],
      },
    },
  } as unknown as LibraryFile_Serialize;
}

function job(state: Job_Serialize["state"], fields: Partial<Job_Serialize> = {}): Job_Serialize {
  return {
    id: 1,
    kind: JOB_KINDS.subtitleSync,
    title: "Sync subtitle track 1000 of Film.mkv with alass",
    subject: "/f.mkv",
    state,
    progress: null,
    message: null,
    error: null,
    ...fields,
  } as Job_Serialize;
}

describe("subtitle sync", () => {
  it("offers the own audio tracks, kept ones first, and starts with the first kept", () => {
    const choices = audioChoices(file());
    expect(choices).toEqual([
      { id: 2, label: "Audio track 2 · DE · AAC · 2.0", kept: true },
      { id: 1, label: "Audio track 1 · EN · AC3 · 5.1 (removed)", kept: false },
    ]);
    expect(defaultAudio(choices)).toBe(2);
    expect(defaultAudio([])).toBeNull();
  });

  it("tells a sync taken from one refused", () => {
    expect(describeSyncEnded(job("succeeded", { message: "Synced Film.en.srt of Film.mkv with alass: shifted by −2.0 s." })))
      .toEqual({ text: "Synced Film.en.srt of Film.mkv with alass: shifted by −2.0 s.", applied: true, warning: false });
    const refused = describeSyncEnded(job("succeeded", { message: "Not applied: alass moved the cues unevenly." }));
    expect(refused?.applied).toBe(false);
    expect(refused?.warning).toBe(true);
    expect(describeSyncEnded(job("failed", { error: "alass could not sync" }))?.text).toContain("failed: alass could not sync");
    expect(describeSyncEnded(job("running"))).toBeNull();
    expect(isActiveSync(job("queued"))).toBe(true);
    expect(isActiveSync(job("succeeded"))).toBe(false);
  });
});
