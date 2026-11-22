import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { INFO_MS, MAX_TOASTS, currentToasts, dismissToast, showToast, subscribeToasts } from "./toasts";

describe("toasts", () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => {
    for (const toast of currentToasts()) dismissToast(toast.id);
    vi.useRealTimers();
  });

  it("lets an info go by itself, a warning stays until closed", () => {
    const changes = vi.fn();
    const stop = subscribeToasts(changes);
    showToast("Added 3 files.");
    const warning = showToast("1 path could not be read.", "warning");
    expect(currentToasts().map((t) => t.text)).toEqual(["Added 3 files.", "1 path could not be read."]);

    vi.advanceTimersByTime(INFO_MS);
    expect(currentToasts().map((t) => t.id)).toEqual([warning]);
    dismissToast(warning);
    expect(currentToasts()).toEqual([]);
    expect(changes).toHaveBeenCalledTimes(4);
    stop();
  });

  it("keeps only the newest few", () => {
    for (let i = 0; i < MAX_TOASTS + 2; i++) showToast(`Message ${i}`, "warning");
    const texts = currentToasts().map((t) => t.text);
    expect(texts).toHaveLength(MAX_TOASTS);
    expect(texts[texts.length - 1]).toBe(`Message ${MAX_TOASTS + 1}`);
  });
});

describe("toast actions", () => {
  it("keeps an action with its toast", () => {
    const run = vi.fn();
    const id = showToast("Remuxed 2 files.", "info", { label: "Open folder", run });
    const toast = currentToasts().find((t) => t.id === id);
    expect(toast?.action?.label).toBe("Open folder");
    toast?.action?.run();
    expect(run).toHaveBeenCalledOnce();
    dismissToast(id);
  });
});
