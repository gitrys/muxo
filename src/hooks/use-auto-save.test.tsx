import { act, renderHook } from "@testing-library/react";
import { useState } from "react";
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

  /** The hook over a page that keeps what `save` took, trimmed, once the test lets it answer. */
  function slowPage() {
    const answers: (() => void)[] = [];
    const save = vi.fn();
    const hook = renderHook(() => {
      const [saved, setSaved] = useState("A");
      const draft = useDraft<string>();
      const auto = useAutoSave({
        saved,
        save: (value: string) => {
          save(value);
          return new Promise<boolean>((resolve) =>
            answers.push(() => {
              setSaved(value.trim());
              resolve(true);
            }),
          );
        },
        what: "Names",
        draft,
      });
      return { ...auto, saved };
    });
    return { ...hook, save, answers };
  }
  const pause = () => act(() => vi.advanceTimersByTimeAsync(AUTO_SAVE_DELAY_MS));

  it("saves one after the other, the newest last", async () => {
    const { result, save, answers } = slowPage();
    act(() => result.current.set("B"));
    await pause();
    act(() => result.current.set("C"));
    await pause();
    expect(save.mock.calls).toEqual([["B"]]);
    expect(result.current.shown).toBe("C");
    await act(async () => answers[0]());
    expect(save.mock.calls).toEqual([["B"], ["C"]]);
    await act(async () => answers[1]());
    expect(result.current.saved).toBe("C");
    expect(result.current.changed).toBe(false);
    // Undo brings back what the last save replaced.
    const undo = vi.mocked(showToast).mock.lastCall?.[2] as ToastAction;
    act(() => undo.run());
    expect(save).toHaveBeenLastCalledWith("B");
  });

  it("saves a change taken back while it was on its way, also when the page goes", async () => {
    const stays = slowPage();
    act(() => stays.result.current.set("B"));
    await pause();
    act(() => stays.result.current.set("A"));
    await act(async () => stays.answers[0]());
    await pause();
    expect(stays.save).toHaveBeenLastCalledWith("A");

    const goes = slowPage();
    act(() => goes.result.current.set("B"));
    await pause();
    act(() => goes.result.current.set("A"));
    goes.unmount();
    await act(async () => goes.answers[0]());
    expect(goes.save.mock.calls).toEqual([["B"], ["A"]]);
  });

  it("keeps the space typed before the next word though the backend trims it", async () => {
    const { result, answers, save } = slowPage();
    act(() => result.current.set("Web "));
    await pause();
    await act(async () => answers[0]());
    expect(result.current.saved).toBe("Web");
    expect(result.current.shown).toBe("Web ");
    expect(result.current.changed).toBe(false);
    await pause();
    expect(save).toHaveBeenCalledTimes(1);
  });
});
