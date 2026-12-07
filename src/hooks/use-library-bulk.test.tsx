import { act, renderHook } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { commands } from "@/bindings";
import type { NoHiPlan } from "@/lib/bulk-tracks";
import { currentToasts, dismissToast } from "@/lib/toasts";
import { useLibrary } from "./use-library";

// The list itself never arrives: these tests only send from the bulk editor.
vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  return {
    ...actual,
    commands: {
      ...actual.commands,
      librarySnapshot: vi.fn(() => new Promise(() => {})),
      extractSubtitle: vi.fn(() => Promise.resolve({ status: "ok" as const, data: 1 })),
      editTracks: vi.fn(() => Promise.resolve({ status: "ok" as const, data: { applied: 2, skipped: [] } })),
    },
    events: {
      ...actual.events,
      libraryChanged: { listen: vi.fn(() => Promise.resolve(() => {})) },
    },
  };
});

const PGS = "Image subtitles cannot be saved as SRT.";
const REMUX = "Waits for or is in a remux";

/** "Subtitles · EN · SDH" of a season: E01 and E02 SRT, E03 an image subtitle. */
const PLAN: NoHiPlan = {
  title: "Subtitles · EN · SDH",
  targets: [
    { path: "/tv/Show S01E01.mkv", trackId: 2 },
    { path: "/tv/Show S01E02.mkv", trackId: 2 },
  ],
  skipped: [{ reason: PGS, count: 1 }],
};

afterEach(() => {
  for (const toast of currentToasts()) dismissToast(toast.id);
  vi.mocked(commands.extractSubtitle).mockClear();
  vi.mocked(commands.editTracks).mockClear();
});

describe("useLibrary: “Add as track without HI” from the bulk editor (D164)", () => {
  it("queues one job per track in turn and says where they run and what was left out", async () => {
    const { result } = renderHook(() => useLibrary());
    await act(() => result.current.addWithoutHi(PLAN));

    expect(vi.mocked(commands.extractSubtitle).mock.calls).toEqual([
      ["/tv/Show S01E01.mkv", 2, "addNoHi", null],
      ["/tv/Show S01E02.mkv", 2, "addNoHi", null],
    ]);
    expect(currentToasts().map((t) => [t.text, t.tone])).toEqual([
      [`Adding Subtitles · EN · SDH without HI in 2 episodes. 1 left out: ${PGS}`, "warning"],
    ]);
  });

  it("names an episode the backend refuses, e.g. one in a remux, as left out", async () => {
    vi.mocked(commands.extractSubtitle)
      .mockResolvedValueOnce({ status: "ok", data: 1 })
      .mockResolvedValueOnce({ status: "error", error: { kind: "internal", message: REMUX } });
    const { result } = renderHook(() => useLibrary());
    await act(() => result.current.addWithoutHi(PLAN));

    expect(vi.mocked(commands.extractSubtitle)).toHaveBeenCalledTimes(2);
    expect(currentToasts().map((t) => [t.text, t.tone])).toEqual([
      [`Adding Subtitles · EN · SDH without HI in 1 episode. 2 left out: ${PGS} (1×) ${REMUX} (1×)`, "warning"],
    ]);
  });

  it("is an info when nothing is left out", async () => {
    const { result } = renderHook(() => useLibrary());
    await act(() => result.current.addWithoutHi({ ...PLAN, skipped: [] }));
    expect(currentToasts().map((t) => [t.text, t.tone])).toEqual([
      ["Adding Subtitles · EN · SDH without HI in 2 episodes", "info"],
    ]);
  });
});

describe("useLibrary: changes from the bulk editor (D128, D157)", () => {
  const EDITS = [
    { path: "/tv/Show S01E02.mkv", trackId: 1, change: { flag: "language" as const, value: "no" } },
    { path: "/tv/Show S01E03.mkv", trackId: 1, change: { flag: "language" as const, value: "no" } },
  ];
  const TEXT = "Set the language of Audio · NB to no in 2 episodes";

  it("sends all changes as one step and says what was changed when every episode took them", async () => {
    const { result } = renderHook(() => useLibrary());
    await act(() => result.current.editTracks(EDITS, TEXT));
    expect(vi.mocked(commands.editTracks).mock.lastCall).toEqual([EDITS]);
    expect(currentToasts().map((t) => [t.text, t.tone])).toEqual([[TEXT, "info"]]);
  });

  it("shows a refusal as the error, never as a done change", async () => {
    vi.mocked(commands.editTracks).mockResolvedValueOnce({
      status: "error",
      error: { kind: "internal", message: "The library is busy" },
    });
    const { result } = renderHook(() => useLibrary());
    await act(() => result.current.editTracks(EDITS, TEXT));
    expect(result.current.error).toBe("The library is busy");
    expect(currentToasts()).toEqual([]);
  });

  it("warns with what was changed and the episodes left out", async () => {
    vi.mocked(commands.editTracks).mockResolvedValueOnce({
      status: "ok",
      data: { applied: 1, skipped: [{ path: "/tv/Show S01E03.mkv", reason: REMUX }] },
    });
    const { result } = renderHook(() => useLibrary());
    await act(() => result.current.editTracks(EDITS, TEXT));
    expect(currentToasts().map((t) => [t.text, t.tone])).toEqual([
      [`${TEXT}. Left out: Show S01E03.mkv (${REMUX})`, "warning"],
    ]);
  });
});
