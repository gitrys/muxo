import { renderHook, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { commands, type AppUpdate_Serialize } from "@/bindings";
import { showNotice, showToast } from "@/lib/toasts";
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
  vi.mocked(showToast).mockReset();
});

describe("useAppUpdateAtStart (D177, D193)", () => {
  it("returns what the search at start found, for the activity center, without a toast", async () => {
    vi.mocked(commands.checkAppUpdate).mockResolvedValue(ok(found(true, true)));
    const { result } = renderHook(() => useAppUpdateAtStart());
    expect(result.current).toBeNull();
    await waitFor(() => expect(result.current?.newer).toBe(true));
    expect(commands.checkAppUpdate).toHaveBeenCalledWith(false);
    expect(result.current?.state.latest).toBe("0.8.0");
    expect(showNotice).not.toHaveBeenCalled();
    expect(showToast).not.toHaveBeenCalled();
  });

  it("stays null when the search failed", async () => {
    vi.mocked(commands.checkAppUpdate).mockResolvedValue({ status: "error", error: { kind: "Io", message: "offline" } } as never);
    const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
    const { result } = renderHook(() => useAppUpdateAtStart());
    await waitFor(() => expect(warn).toHaveBeenCalled());
    expect(result.current).toBeNull();
    warn.mockRestore();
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
