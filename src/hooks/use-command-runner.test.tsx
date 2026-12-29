import { act, renderHook } from "@testing-library/react";
import { expect, it } from "vitest";
import type { Outcome } from "@/lib/backend";
import { useCommandRunner } from "./use-command-runner";

const refused: Outcome<number> = { status: "error", error: { message: "The file is in a remux." } };

it("shows a refusal and a call that did not arrive, and clears them with the next action", async () => {
  const { result } = renderHook(() => useCommandRunner());

  let answer: Outcome<number> | undefined;
  await act(async () => void (answer = await result.current.run(() => Promise.resolve(refused), "Moving failed")));
  expect(result.current.error).toBe("The file is in a remux.");
  expect(answer).toEqual(refused);

  await act(async () => void (await result.current.run(() => Promise.reject(new Error("gone")), "Moving failed")));
  expect(result.current.error).toBe("Moving failed: Error: gone");

  await act(async () => void (answer = await result.current.run(() => Promise.resolve({ status: "ok", data: 3 }), "Moving failed")));
  expect(result.current.error).toBeNull();
  expect(answer).toEqual({ status: "ok", data: 3 });
});
