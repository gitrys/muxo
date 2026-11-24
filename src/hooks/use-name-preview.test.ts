import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Naming } from "@/bindings";

const previewTrackNames = vi.fn();
vi.mock("@/bindings", () => ({ commands: { previewTrackNames } }));

const { cachedNamePreview, prefetchNamePreview } = await import("./use-name-preview");

/** A naming that differs per test, so the kept answers of one test do not reach the next. */
function naming(audio: string): Naming {
  return { audio } as unknown as Naming;
}

const rows = [{ track: "Audio en, AC3 5.1", name: "English AC3 5.1" }];

describe("prefetchNamePreview", () => {
  beforeEach(() => previewTrackNames.mockReset());

  it("keeps the answer, so the page shows it at once", async () => {
    previewTrackNames.mockResolvedValue({ status: "ok", data: rows });
    expect(cachedNamePreview(naming("a"))).toBeNull();
    await prefetchNamePreview(naming("a"));
    expect(cachedNamePreview(naming("a"))).toEqual(rows);
  });

  it("asks only once for the same rules", async () => {
    previewTrackNames.mockResolvedValue({ status: "ok", data: rows });
    await prefetchNamePreview(naming("b"));
    await prefetchNamePreview(naming("b"));
    expect(previewTrackNames).toHaveBeenCalledTimes(1);
  });

  it("keeps no failure, so the page asks again and shows it", async () => {
    previewTrackNames.mockResolvedValueOnce({ status: "error", error: { kind: "invalid", message: "bad" } });
    await prefetchNamePreview(naming("c"));
    expect(cachedNamePreview(naming("c"))).toBeNull();
    previewTrackNames.mockRejectedValueOnce(new Error("gone"));
    await expect(prefetchNamePreview(naming("c"))).resolves.toBeUndefined();
    expect(cachedNamePreview(naming("c"))).toBeNull();
  });
});
