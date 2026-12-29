import { act, renderHook, waitFor } from "@testing-library/react";
import { expect, it, vi } from "vitest";
import { commands, type KeyStatus_Serialize } from "@/bindings";
import { rereadKeys } from "./use-service-key";
import { useTmdb } from "./use-tmdb";

vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  return { ...actual, commands: { ...actual.commands, tmdbStatus: vi.fn() } };
});

const ok = (state: KeyStatus_Serialize["state"]) => Promise.resolve({ status: "ok" as const, data: { state, note: null } });

// The keys of a restored backup were taken, but the window went on saying "no key" until a restart
// (D245).
it("shows a key taken from a backup without a restart", async () => {
  vi.mocked(commands.tmdbStatus).mockReturnValueOnce(ok("none"));
  const { result, unmount } = renderHook(() => useTmdb());
  await waitFor(() => expect(result.current.status?.state).toBe("none"));

  vi.mocked(commands.tmdbStatus).mockReturnValue(ok("saved"));
  act(() => rereadKeys());
  await waitFor(() => expect(result.current.status?.state).toBe("saved"));

  unmount();
  rereadKeys();
  expect(commands.tmdbStatus).toHaveBeenCalledTimes(2);
});
