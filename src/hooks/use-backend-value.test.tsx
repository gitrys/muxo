import { act, renderHook, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { useBackendValue } from "./use-backend-value";

type Value = { a: boolean; b: boolean };
type Answer = Awaited<ReturnType<Parameters<ReturnType<typeof useBackendValue<Value>>["put"]>[1]>>;

const read = () => Promise.resolve({ status: "ok" as const, data: { a: false, b: false } });
const refused = { status: "error", error: { kind: "io", message: "The disk is full" } } as unknown as Answer;

async function loaded() {
  const hook = renderHook(() => useBackendValue<Value>(read, "The settings"));
  await waitFor(() => expect(hook.result.current.value).not.toBeNull());
  /** Puts `next`; answers when told to. */
  const put = (next: Value) => {
    let answer: (value: Answer) => void = () => {};
    const write = vi.fn(() => new Promise<Answer>((resolve) => (answer = resolve)));
    act(() => void hook.result.current.put(next, write));
    return { write, answer: (value: Answer) => act(async () => answer(value)) };
  };
  return { ...hook, put };
}

describe("useBackendValue: put", () => {
  it("shows a change at once and writes the next one after it, so none is lost", async () => {
    const { result, put } = await loaded();
    const first = put({ a: true, b: false });
    expect(result.current.value).toEqual({ a: true, b: false });
    const second = put({ ...(result.current.value as Value), b: true });
    await waitFor(() => expect(first.write).toHaveBeenCalled());
    expect(second.write).not.toHaveBeenCalled();

    await first.answer({ status: "ok", data: { a: true, b: false } });
    // The answer to the first does not take the second back.
    expect(result.current.value).toEqual({ a: true, b: true });
    expect(result.current.busy).toBe(true);
    await waitFor(() => expect(second.write).toHaveBeenCalled());
    await second.answer({ status: "ok", data: { a: true, b: true } });
    expect(result.current.value).toEqual({ a: true, b: true });
    expect(result.current.busy).toBe(false);
  });

  it("shows what the backend has after a refusal, with the reason", async () => {
    const { result, put } = await loaded();
    const change = put({ a: true, b: true });
    await waitFor(() => expect(change.write).toHaveBeenCalled());
    await change.answer(refused);
    expect(result.current.value).toEqual({ a: false, b: false });
    expect(result.current.error).toBe("The disk is full");
  });
});
