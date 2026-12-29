import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  INFO_ACTION_MS,
  INFO_MS,
  MAX_TOASTS,
  createNoticeSlot,
  currentToasts,
  dismissToast,
  holdToast,
  releaseToast,
  showNotice,
  showToast,
  subscribeToasts,
} from "./toasts";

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

describe("toast clock (ta02 F5, WCAG 2.2.1)", () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => {
    for (const toast of currentToasts()) dismissToast(toast.id);
    vi.useRealTimers();
  });
  const shown = (id: number) => currentToasts().some((t) => t.id === id);

  it("gives an info with a button longer than a plain one", () => {
    const id = showToast("Remuxed 2 files.", "info", { label: "Open folder", run: () => {} });
    vi.advanceTimersByTime(INFO_MS);
    expect(shown(id)).toBe(true);
    vi.advanceTimersByTime(INFO_ACTION_MS - INFO_MS);
    expect(shown(id)).toBe(false);
  });

  it("waits while the mouse is over it and runs again from the start after", () => {
    const id = showToast("Added 3 files.");
    vi.advanceTimersByTime(INFO_MS - 1000);
    holdToast(id, "pointer");
    vi.advanceTimersByTime(INFO_MS * 3);
    expect(shown(id)).toBe(true);
    releaseToast(id, "pointer");
    vi.advanceTimersByTime(INFO_MS - 1);
    expect(shown(id)).toBe(true);
    vi.advanceTimersByTime(1);
    expect(shown(id)).toBe(false);
  });

  it("stays held while either the mouse or the focus is in it", () => {
    const id = showToast("Added 3 files.");
    holdToast(id, "pointer");
    holdToast(id, "focus");
    releaseToast(id, "pointer");
    vi.advanceTimersByTime(INFO_MS * 2);
    expect(shown(id)).toBe(true);
    releaseToast(id, "focus");
    vi.advanceTimersByTime(INFO_MS);
    expect(shown(id)).toBe(false);
  });

  it("never starts a clock for a warning", () => {
    const id = showToast("1 path could not be read.", "warning");
    holdToast(id, "pointer");
    releaseToast(id, "pointer");
    vi.advanceTimersByTime(INFO_ACTION_MS * 2);
    expect(shown(id)).toBe(true);
  });
});

describe("notices", () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => {
    for (const toast of currentToasts()) dismissToast(toast.id);
    vi.useRealTimers();
  });

  it("stays without a time limit and is never pushed out by newer toasts", () => {
    const notice = showNotice("Missing tools: MKVToolNix.", "warning");
    for (let i = 0; i < MAX_TOASTS + 2; i++) showToast(`Added ${i} files.`);
    vi.advanceTimersByTime(INFO_MS * 2);
    expect(currentToasts().map((t) => t.id)).toContain(notice);
    // The ordinary toasts made room and ran out.
    expect(currentToasts()).toHaveLength(1);
  });

  it("is shown while its reason lasts, once per key, and goes with the reason", () => {
    const slot = createNoticeSlot();
    const notice = { key: "job-7", text: "Analysis stopped.", tone: "warning" as const };
    slot.update(notice);
    slot.update(notice);
    expect(currentToasts().map((t) => t.text)).toEqual(["Analysis stopped."]);

    // Closed by the user: it does not come back while nothing new happened.
    dismissToast(currentToasts()[0].id);
    slot.update(notice);
    expect(currentToasts()).toEqual([]);

    // A new occurrence (another job) shows again; the reason gone closes it.
    slot.update({ ...notice, key: "job-8" });
    expect(currentToasts()).toHaveLength(1);
    slot.update(null);
    expect(currentToasts()).toEqual([]);
  });

  it("does what the notice given last says, though its toast stays the same", () => {
    const slot = createNoticeSlot();
    const notice = { key: "tools", text: "Missing tools.", tone: "warning" as const };
    const [before, now] = [vi.fn(), vi.fn()];
    slot.update({ ...notice, action: { label: "Show tools", run: before } });
    const { id } = currentToasts()[0];
    slot.update({ ...notice, action: { label: "Show tools", run: now } });
    expect(currentToasts()[0].id).toBe(id);
    currentToasts()[0].action?.run();
    expect(before).not.toHaveBeenCalled();
    expect(now).toHaveBeenCalledOnce();
    slot.close();
  });
});
