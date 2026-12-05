import { describe, expect, it } from "vitest";
import type { CueRow } from "@/bindings";
import { CueCache, NO_CUES, noCues } from "./cue-cache";
import type { BatchRow } from "./subtitle-batch";

const cue = (index: number, startMs: number): CueRow => ({ index, start: "", startMs, endMs: startMs + 2_000, text: `line ${index}` });

/** A reader whose answers the test gives, in any order. */
function reader() {
  const calls: Array<{ path: string; trackId: number; answer: (cues: CueRow[]) => void; fail: (e: Error) => void }> = [];
  const read = (path: string, trackId: number) =>
    new Promise<CueRow[]>((resolve, reject) => calls.push({ path, trackId, answer: resolve, fail: reject }));
  return { calls, read };
}

const settled = () => new Promise((resolve) => setTimeout(resolve, 0));

describe("CueCache", () => {
  it("reads a subtitle once per version and keeps the cues shown until the new ones come", async () => {
    const r = reader();
    const cache = new CueCache(r.read);
    void cache.want("film.mkv", 3, "v1");
    void cache.want("film.mkv", 3, "v1");
    expect(r.calls).toHaveLength(1);
    expect(cache.state("film.mkv", 3)).toBe(NO_CUES);
    r.calls[0].answer([cue(1, 1000)]);
    await settled();
    const first = cache.state("film.mkv", 3);
    expect(first.cues).toEqual([cue(1, 1000)]);

    void cache.want("film.mkv", 3, "v2");
    expect(r.calls).toHaveLength(2);
    expect(cache.state("film.mkv", 3)).toBe(first);
    r.calls[1].answer([cue(1, 2000)]);
    await settled();
    expect(cache.state("film.mkv", 3).cues).toEqual([cue(1, 2000)]);
  });

  it("reads again after Apply, though the version stays the same", async () => {
    // Moving the lines by hand keeps the cue count: the version shows no change (plan 23).
    const r = reader();
    const cache = new CueCache(r.read);
    void cache.want("film.mkv", 3, "v1");
    r.calls[0].answer([cue(1, 1000)]);
    await settled();
    void cache.refresh("film.mkv", 3);
    expect(r.calls).toHaveLength(2);
    r.calls[1].answer([cue(1, 1500)]);
    await settled();
    expect(cache.state("film.mkv", 3).cues).toEqual([cue(1, 1500)]);
  });

  it("drops an older answer that comes after a newer one", async () => {
    const r = reader();
    const cache = new CueCache(r.read);
    void cache.want("film.mkv", 3, "v1");
    void cache.want("film.mkv", 3, "v2");
    r.calls[1].answer([cue(1, 2000)]);
    await settled();
    r.calls[0].answer([cue(1, 1000)]);
    await settled();
    expect(cache.state("film.mkv", 3).cues).toEqual([cue(1, 2000)]);
  });

  it("keeps the last cues and names the error when a read fails", async () => {
    const r = reader();
    const cache = new CueCache(r.read);
    void cache.want("film.mkv", 3, "v1");
    r.calls[0].answer([cue(1, 1000)]);
    await settled();
    void cache.want("film.mkv", 3, "v2");
    r.calls[1].fail(new Error("The cues could not be read: gone"));
    await settled();
    expect(cache.state("film.mkv", 3)).toEqual({ cues: [cue(1, 1000)], error: "The cues could not be read: gone" });
  });

  it("tells its listeners when cues come", async () => {
    const r = reader();
    const cache = new CueCache(r.read);
    let told = 0;
    const stop = cache.subscribe(() => told++);
    void cache.want("film.mkv", 3, "v1");
    r.calls[0].answer([]);
    await settled();
    expect(told).toBe(1);
    stop();
    void cache.refresh("film.mkv", 3);
    r.calls[1].answer([]);
    await settled();
    expect(told).toBe(1);
  });

  it("prefetches one subtitle after another and stops when told", async () => {
    const r = reader();
    const cache = new CueCache(r.read);
    const stop = cache.prefetch([
      { path: "a.mkv", trackId: 3, version: "v1" },
      { path: "b.mkv", trackId: 4, version: "v1" },
      { path: "c.mkv", trackId: 5, version: "v1" },
    ]);
    expect(r.calls.map((c) => c.path)).toEqual(["a.mkv"]);
    r.calls[0].answer([]);
    await settled();
    expect(r.calls.map((c) => c.path)).toEqual(["a.mkv", "b.mkv"]);
    stop();
    r.calls[1].answer([]);
    await settled();
    expect(r.calls.map((c) => c.path)).toEqual(["a.mkv", "b.mkv"]);
  });

  it("forgets the subtitles that left the list", async () => {
    const r = reader();
    const cache = new CueCache(r.read);
    void cache.want("a.mkv", 3, "v1");
    void cache.want("b.mkv", 4, "v1");
    r.calls[0].answer([cue(1, 0)]);
    r.calls[1].answer([cue(1, 0)]);
    await settled();
    cache.keep([{ path: "b.mkv", trackId: 4, version: "v1" }]);
    expect(cache.state("a.mkv", 3)).toBe(NO_CUES);
    expect(cache.state("b.mkv", 4).cues).toHaveLength(1);
  });
});

describe("noCues", () => {
  const row = { srt: true, missing: false } as BatchRow;
  it("names why a subtitle shows no cues", () => {
    expect(noCues(null)).toBe("No subtitle is open.");
    expect(noCues({ ...row, missing: true })).toBe("Muxo's copy of this subtitle is missing.");
    expect(noCues({ ...row, srt: false })).toBe("Muxo shows the cues of SRT subtitles only.");
    expect(noCues(row)).toBeNull();
  });
});
