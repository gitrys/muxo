import { act, renderHook, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { commands, type RuleSet_Serialize } from "@/bindings";
import { dismissToast, showToast, type ToastAction } from "@/lib/toasts";
import { RULES_SAVE_DELAY_MS, useRules } from "./use-rules";

vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  return {
    ...actual,
    commands: { ...actual.commands, rules: vi.fn(), defaultRules: vi.fn(), setRules: vi.fn(), resetRules: vi.fn() },
  };
});
vi.mock("@/lib/toasts", () => ({ showToast: vi.fn(() => 7), dismissToast: vi.fn() }));
vi.mock("@/hooks/use-name-preview", () => ({ prefetchNamePreview: vi.fn() }));

const ok = <T,>(data: T) => ({ status: "ok" as const, data });

// Only identity and a changed part matter here: `isChanged` compares the whole value.
const RULES = { profiles: [], naming: {} } as unknown as RuleSet_Serialize;
const renamed = (rules: RuleSet_Serialize) => ({ ...rules, profiles: [{ name: "New" }] }) as unknown as RuleSet_Serialize;

beforeEach(() => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
  vi.mocked(commands.rules).mockReset().mockResolvedValue(ok(RULES));
  vi.mocked(commands.defaultRules).mockReset().mockResolvedValue(ok(RULES));
  vi.mocked(commands.setRules).mockReset().mockImplementation((rules) => Promise.resolve(ok(rules as RuleSet_Serialize)));
  vi.mocked(showToast).mockClear();
  vi.mocked(dismissToast).mockClear();
});
afterEach(() => vi.useRealTimers());

async function loaded() {
  const hook = renderHook(() => useRules());
  await waitFor(() => expect(hook.result.current.draft).not.toBeNull());
  return hook;
}

describe("useRules saves by itself (W8, D207)", () => {
  it("saves after a pause, once for several changes, and offers Undo", async () => {
    const { result } = await loaded();
    act(() => result.current.change(renamed));
    act(() => result.current.change((r) => r));
    expect(result.current.changed).toBe(true);
    expect(commands.setRules).not.toHaveBeenCalled();

    await act(() => vi.advanceTimersByTimeAsync(RULES_SAVE_DELAY_MS));
    expect(commands.setRules).toHaveBeenCalledTimes(1);
    await waitFor(() => expect(result.current.changed).toBe(false));
    expect(showToast).toHaveBeenCalledWith(expect.stringContaining("Rules saved"), "info", expect.anything());

    const undo = vi.mocked(showToast).mock.lastCall?.[2] as ToastAction;
    await act(async () => undo.run());
    expect(vi.mocked(commands.setRules).mock.lastCall?.[0]).toBe(RULES);
    await waitFor(() => expect(result.current.saved).toBe(RULES));
  });

  it("keeps a refused draft with the reason, and takes it back on request", async () => {
    vi.mocked(commands.setRules).mockResolvedValue({ status: "error", error: { kind: "Invalid", message: "A profile needs a name" } } as never);
    const { result } = await loaded();
    act(() => result.current.change(renamed));
    await act(() => vi.advanceTimersByTimeAsync(RULES_SAVE_DELAY_MS));
    await waitFor(() => expect(result.current.error).toBe("A profile needs a name"));
    expect(result.current.changed).toBe(true);
    expect(showToast).not.toHaveBeenCalled();

    act(() => result.current.discard());
    expect(result.current.changed).toBe(false);
    expect(result.current.error).toBeNull();
  });

  it("saves a waiting change at once on flush, e.g. when the settings are left", async () => {
    const { result } = await loaded();
    act(() => result.current.change(renamed));
    await act(() => result.current.flush());
    expect(commands.setRules).toHaveBeenCalledTimes(1);
    await act(() => vi.advanceTimersByTimeAsync(RULES_SAVE_DELAY_MS));
    expect(commands.setRules).toHaveBeenCalledTimes(1);
  });
});
