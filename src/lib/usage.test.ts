import { describe, expect, it } from "vitest";
import { emptyUsage, flowMatrix, normalizeLabel, parseUsage, rankedUses, recordFlow, recordUse } from "./usage";

describe("usage tracking (W2, D211)", () => {
  it("names a control the same each time, without file names or numbers", () => {
    expect(normalizeLabel("Select  Film.2023.mkv")).toBe("Select …");
    expect(normalizeLabel("Process 12 selected")).toBe("Process # selected");
  });

  it("counts uses per tab and way, ranks them, and counts moves between tabs", () => {
    let store = emptyUsage(1);
    store = recordUse(store, "main", "Remux", "click", 2);
    store = recordUse(store, "main", "Remux", "click", 3);
    store = recordUse(store, "main", "Search subtitles online", "right-click", 4);
    store = recordUse(store, "online", "Search", "click", 5);
    store = recordFlow(recordFlow(recordFlow(store, "main", "online"), "main", "online"), "main", "main");
    const ranked = rankedUses(store, "main");
    expect(ranked.map((e) => [e.label, e.count, e.heat])).toEqual([
      ["Remux", 2, 1],
      ["Search subtitles online", 1, 0.5],
    ]);
    expect(rankedUses(store, null)).toHaveLength(3);
    expect(flowMatrix(store, ["main", "online"])).toEqual([
      [0, 2],
      [0, 0],
    ]);
  });

  it("starts anew when the stored value is missing or broken", () => {
    expect(parseUsage(null, 7).since).toBe(7);
    expect(parseUsage("{oops", 7).entries).toEqual({});
    const kept = recordUse(emptyUsage(1), "main", "Remux", "click", 2);
    expect(parseUsage(JSON.stringify(kept), 7)).toEqual(kept);
  });
});
