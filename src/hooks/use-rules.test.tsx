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

  const named = (name: string) => (rules: RuleSet_Serialize) =>
    ({ ...rules, profiles: [{ name }] }) as unknown as RuleSet_Serialize;
  const nameOf = (rules: unknown) => (rules as { profiles: { name: string }[] }).profiles[0]?.name;
  /** `setRules` that answers when told to. */
  function slowSaves() {
    const answers: (() => void)[] = [];
    vi.mocked(commands.setRules).mockImplementation(
      (rules) => new Promise((resolve) => answers.push(() => resolve(ok(rules as RuleSet_Serialize)))),
    );
    return answers;
  }

  it("resets a draft that is still open, so it does not come back when the settings are left", async () => {
    vi.mocked(commands.resetRules).mockReset().mockResolvedValue(ok(RULES));
    const { result } = await loaded();
    act(() => result.current.change(named("Mine")));
    await act(() => result.current.reset());
    expect(result.current.draft).toBe(RULES);
    expect(result.current.changed).toBe(false);
    await act(() => result.current.flush());
    expect(commands.setRules).not.toHaveBeenCalled();
  });

  it("saves a change made while a save runs after it, and one taken back too", async () => {
    const answers = slowSaves();
    const { result } = await loaded();
    act(() => result.current.change(named("B")));
    await act(() => vi.advanceTimersByTimeAsync(RULES_SAVE_DELAY_MS));
    // Back to the saved rules while "B" is on its way.
    act(() => result.current.change(() => RULES));
    await act(() => vi.advanceTimersByTimeAsync(RULES_SAVE_DELAY_MS));
    expect(commands.setRules).toHaveBeenCalledTimes(1);

    await act(async () => answers[0]());
    expect(commands.setRules).toHaveBeenCalledTimes(2);
    expect(vi.mocked(commands.setRules).mock.lastCall?.[0]).toBe(RULES);
    await act(async () => answers[1]());
    expect(result.current.draft).toBe(RULES);
    expect(result.current.changed).toBe(false);
  });

  it("keeps the space typed before the next word though the backend trims it", async () => {
    vi.mocked(commands.setRules).mockImplementation((rules) => Promise.resolve(ok(named(nameOf(rules).trim())(RULES))));
    const { result } = await loaded();
    act(() => result.current.change(named("Web ")));
    await act(() => vi.advanceTimersByTimeAsync(RULES_SAVE_DELAY_MS));
    expect(nameOf(result.current.saved)).toBe("Web");
    expect(nameOf(result.current.draft)).toBe("Web ");
    expect(result.current.changed).toBe(false);
    // Left: nothing to save, and the field shows what was kept.
    await act(() => result.current.flush());
    expect(commands.setRules).toHaveBeenCalledTimes(1);
    expect(nameOf(result.current.draft)).toBe("Web");
  });
});
