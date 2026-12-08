import { act, renderHook, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { commands, type Job_Serialize, type JobState } from "@/bindings";
import { useSoundReady, type SoundTracks } from "./use-sound-ready";

vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  return { ...actual, commands: { ...actual.commands, audioSyncSound: vi.fn() } };
});

const ok = <T,>(data: T) => ({ status: "ok" as const, data });
const TRACKS: SoundTracks = { reference: "D:\\BD.mkv", referenceTrack: 1, other: "E:\\WEB.mkv", otherTrack: 2 };

function job(id: number, state: JobState, progress: number | null = null): Job_Serialize {
  return {
    id,
    kind: "audio-sound",
    title: "",
    subject: null,
    track: null,
    state,
    progress,
    message: null,
    error: null,
    outcome: null,
    attempts: 1,
    createdAt: null,
    updatedAt: null,
  };
}

beforeEach(() => {
  vi.mocked(commands.audioSyncSound).mockReset().mockResolvedValue(ok({ state: "ready" }));
});

describe("useSoundReady (D155)", () => {
  it("asks for the sound of the tracks shown and is ready when the backend keeps it", async () => {
    const { result } = renderHook(() => useSoundReady([], "pair-1", TRACKS));
    expect(result.current.soundNow).toEqual({ state: "asking" });
    await waitFor(() => expect(result.current.soundNow).toEqual({ state: "ready" }));
    expect(commands.audioSyncSound).toHaveBeenCalledWith("D:\\BD.mkv", 1, "E:\\WEB.mkv", 2);
  });

  it("asks nothing before there is a measurement", () => {
    const { result } = renderHook(() => useSoundReady([], null, null));
    expect(result.current.soundNow).toEqual({ state: "asking" });
    expect(commands.audioSyncSound).not.toHaveBeenCalled();
  });

  it("follows the job preparing the sound and asks once more when it succeeded", async () => {
    vi.mocked(commands.audioSyncSound).mockResolvedValueOnce(ok({ state: "preparing", job: 7 }));
    const { result, rerender } = renderHook(({ jobs }) => useSoundReady(jobs, "pair-1", TRACKS), {
      initialProps: { jobs: [job(7, "running", 0.42)] },
    });
    await waitFor(() => expect(result.current.soundNow).toEqual({ state: "preparing", percent: 42 }));
    expect(commands.audioSyncSound).toHaveBeenCalledTimes(1);

    rerender({ jobs: [job(7, "succeeded")] });
    await waitFor(() => expect(result.current.soundNow).toEqual({ state: "ready" }));
    expect(commands.audioSyncSound).toHaveBeenCalledTimes(2);
    // The job stays succeeded in the list: it is not asked again for it.
    rerender({ jobs: [job(7, "succeeded")] });
    expect(commands.audioSyncSound).toHaveBeenCalledTimes(2);
  });

  it("says why a job preparing it failed", async () => {
    vi.mocked(commands.audioSyncSound).mockResolvedValueOnce(ok({ state: "preparing", job: 8 }));
    const failed = { ...job(8, "failed"), message: "ffmpeg stopped." };
    const { result } = renderHook(() => useSoundReady([failed], "pair-1", TRACKS));
    await waitFor(() => expect(result.current.soundNow).toEqual({ state: "failed", message: "ffmpeg stopped." }));
  });

  it("asks again on askSoundAgain, e.g. after Play failed", async () => {
    const { result } = renderHook(() => useSoundReady([], "pair-1", TRACKS));
    await waitFor(() => expect(result.current.soundNow).toEqual({ state: "ready" }));
    vi.mocked(commands.audioSyncSound).mockResolvedValueOnce(ok({ state: "noOutput", message: "No sound card." }));
    act(() => result.current.askSoundAgain());
    await waitFor(() => expect(result.current.soundNow).toEqual({ state: "noOutput", message: "No sound card." }));
    expect(commands.audioSyncSound).toHaveBeenCalledTimes(2);
  });
});
