import { act, renderHook, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { commands } from "@/bindings";
import { DEFAULT_LOOK } from "@/lib/audio-view";
import { LOOK_SAVE_DELAY_MS, useAudioSyncLook } from "./use-audio-sync-look";

vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  return { ...actual, commands: { ...actual.commands, audioSyncLook: vi.fn(), setAudioSyncLook: vi.fn() } };
});

const ok = <T,>(data: T) => ({ status: "ok" as const, data });
const stored = { ...DEFAULT_LOOK, ears: 30 };

beforeEach(() => {
  vi.mocked(commands.audioSyncLook).mockReset().mockResolvedValue(ok(stored));
  // The hook does not use the answer.
  vi.mocked(commands.setAudioSyncLook).mockReset().mockResolvedValue(ok(stored));
});
afterEach(() => vi.useRealTimers());

describe("useAudioSyncLook (D148)", () => {
  it("shows the stored look, a change at once, and saves once after the last change", async () => {
    const { result } = renderHook(() => useAudioSyncLook());
    expect(result.current.look).toEqual(DEFAULT_LOOK);
    await waitFor(() => expect(result.current.look).toEqual(stored));

    vi.useFakeTimers();
    act(() => result.current.keepLook({ ears: 40 }));
    act(() => result.current.keepLook({ zoomMs: 20_000 }));
    expect(result.current.look).toEqual({ ...stored, ears: 40, zoomMs: 20_000 });
    act(() => vi.advanceTimersByTime(LOOK_SAVE_DELAY_MS - 1));
    expect(commands.setAudioSyncLook).not.toHaveBeenCalled();
    act(() => vi.advanceTimersByTime(1));
    expect(commands.setAudioSyncLook).toHaveBeenCalledTimes(1);
    expect(commands.setAudioSyncLook).toHaveBeenCalledWith({ ...stored, ears: 40, zoomMs: 20_000 });
  });

  it("says when saving failed, and clears it once a later save works", async () => {
    vi.mocked(commands.setAudioSyncLook).mockResolvedValueOnce({ status: "error", error: { kind: "io", message: "Disk full." } });
    const { result } = renderHook(() => useAudioSyncLook());
    await waitFor(() => expect(result.current.look).toEqual(stored));

    act(() => result.current.keepLook({ ears: 40 }));
    await waitFor(() => expect(result.current.error).toContain("Disk full."));
    act(() => result.current.keepLook({ ears: 50 }));
    await waitFor(() => expect(result.current.error).toBeNull());
  });

  it("says when the stored look could not be read, and keeps the default", async () => {
    vi.mocked(commands.audioSyncLook).mockResolvedValue({ status: "error", error: { kind: "io", message: "No database." } });
    const { result } = renderHook(() => useAudioSyncLook());
    await waitFor(() => expect(result.current.error).toContain("No database."));
    expect(result.current.look).toEqual(DEFAULT_LOOK);
  });
});
