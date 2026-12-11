import { act, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { showToast, type ToastAction } from "@/lib/toasts";
import { AUTO_SAVE_DELAY_MS, useAutoSave, useDraft } from "./use-auto-save";

vi.mock("@/lib/toasts", () => ({ showToast: vi.fn(() => 1), dismissToast: vi.fn() }));

type Value = { days: number };

function setup(save: (value: Value) => Promise<boolean>, ready = true) {
  return renderHook(
    ({ saved, ready: fine }: { saved: Value; ready: boolean }) => {
      const draft = useDraft<Value>();
      return useAutoSave({ saved, save, ready: fine, what: "Limits", draft });
    },
    { initialProps: { saved: { days: 7 }, ready } },
  );
}

beforeEach(() => {
  vi.useFakeTimers();
  vi.mocked(showToast).mockClear();
});
afterEach(() => vi.useRealTimers());

describe("useAutoSave (W8, D207)", () => {
  it("saves after the pause and offers to undo it", async () => {
    const save = vi.fn(() => Promise.resolve(true));
    const { result } = setup(save);
    act(() => result.current.set({ days: 3 }));
    act(() => result.current.set({ days: 30 }));
    expect(result.current.changed).toBe(true);
    await act(() => vi.advanceTimersByTimeAsync(AUTO_SAVE_DELAY_MS));
    expect(save).toHaveBeenCalledTimes(1);
    expect(save).toHaveBeenCalledWith({ days: 30 });
    expect(showToast).toHaveBeenCalledWith("Limits saved.", "info", expect.anything());

    const undo = vi.mocked(showToast).mock.lastCall?.[2] as ToastAction;
    act(() => undo.run());
    expect(save).toHaveBeenLastCalledWith({ days: 7 });
  });

  it("saves what waits when the page goes (ta02 F3: a page change lost the draft)", () => {
    const save = vi.fn(() => Promise.resolve(true));
    const { result, unmount } = setup(save);
    act(() => result.current.set({ days: 3 }));
    unmount();
    expect(save).toHaveBeenCalledWith({ days: 3 });
  });

  it("holds back while the draft is not ready, and keeps a refused one", async () => {
    const save = vi.fn(() => Promise.resolve(false));
    const { result, rerender, unmount } = setup(save, false);
    act(() => result.current.set({ days: 99 }));
    await act(() => vi.advanceTimersByTimeAsync(AUTO_SAVE_DELAY_MS * 2));
    expect(save).not.toHaveBeenCalled();

    rerender({ saved: { days: 7 }, ready: true });
    await act(() => vi.advanceTimersByTimeAsync(AUTO_SAVE_DELAY_MS));
    expect(save).toHaveBeenCalledTimes(1);
    expect(result.current.changed).toBe(true);
    expect(showToast).not.toHaveBeenCalled();

    act(() => result.current.discard());
    expect(result.current.shown).toEqual({ days: 7 });
    unmount();
    expect(save).toHaveBeenCalledTimes(1);
  });
});
