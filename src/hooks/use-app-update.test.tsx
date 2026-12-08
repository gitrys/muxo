import { renderHook, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { commands, type AppUpdate_Serialize } from "@/bindings";
import { showNotice } from "@/lib/toasts";
import { updateLine, useAppUpdateAtStart } from "./use-app-update";

vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  return {
    ...actual,
    commands: { ...actual.commands, checkAppUpdate: vi.fn(), openReleasePage: vi.fn() },
  };
});
vi.mock("@/lib/toasts", () => ({ showNotice: vi.fn(), showToast: vi.fn() }));

const ok = <T,>(data: T) => ({ status: "ok" as const, data });

function found(newer: boolean, checkedNow: boolean, change: Partial<AppUpdate_Serialize["state"]> = {}): AppUpdate_Serialize {
  return {
    state: { checkAtStart: true, checkedAt: 1_000, latest: "0.8.0", error: null, ...change },
    current: "0.7.0",
    newer,
    checkedNow,
  };
}

beforeEach(() => {
  vi.mocked(commands.checkAppUpdate).mockReset();
  vi.mocked(commands.openReleasePage).mockReset().mockResolvedValue(ok(null));
  vi.mocked(showNotice).mockReset();
});

describe("useAppUpdateAtStart (D177)", () => {
  it("shows a notice with the release page when the search at start found a newer Muxo", async () => {
    vi.mocked(commands.checkAppUpdate).mockResolvedValue(ok(found(true, true)));
    renderHook(() => useAppUpdateAtStart());
    await waitFor(() => expect(showNotice).toHaveBeenCalledTimes(1));
    expect(commands.checkAppUpdate).toHaveBeenCalledWith(false);
    const [text, tone, action] = vi.mocked(showNotice).mock.calls[0] ?? [];
    expect(text).toBe("Muxo 0.8.0 is available.");
    expect(tone).toBe("info");
    expect(action?.label).toBe("Release page");
    action?.run();
    await waitFor(() => expect(commands.openReleasePage).toHaveBeenCalledTimes(1));
  });

  it("stays quiet when the search did not run now, found nothing newer or failed", async () => {
    for (const update of [found(true, false), found(false, true), found(false, true, { error: "offline" })]) {
      vi.mocked(commands.checkAppUpdate).mockResolvedValue(ok(update));
      const { unmount } = renderHook(() => useAppUpdateAtStart());
      await waitFor(() => expect(commands.checkAppUpdate).toHaveBeenCalled());
      await Promise.resolve();
      unmount();
      vi.mocked(commands.checkAppUpdate).mockClear();
    }
    expect(showNotice).not.toHaveBeenCalled();
  });
});

describe("updateLine (D177)", () => {
  it("says what the last search found", () => {
    expect(updateLine(found(false, false, { checkedAt: null, latest: null }))).toBe("Not checked yet.");
    expect(updateLine(found(true, false))).toBe("Muxo 0.8.0 is available.");
    expect(updateLine(found(true, false, { error: "offline" }))).toBe(
      "Muxo 0.8.0 is available. The last check failed: offline",
    );
    expect(updateLine(found(false, false, { error: "offline" }))).toBe("Could not check: offline");
    expect(updateLine(found(false, false, { latest: "0.7.0" }))).toMatch(/^Up to date · checked /);
  });
});
