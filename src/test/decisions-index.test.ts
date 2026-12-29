import { describe, expect, it } from "vitest";
import text from "../../docs/decisions.md?raw";

// docs/decisions.md opens with one row per entry, saying whether it still holds.

const entries = [...text.matchAll(/^## (D\d+) – /gm)].map((m) => m[1]);
const rows = [...text.matchAll(/^\| (D\d+) \| .+ \| (.+) \|$/gm)].map((m) => ({ id: m[1], state: m[2] }));

describe("docs/decisions.md", () => {
  it("gives each number once", () => {
    expect(entries.filter((id, i) => entries.indexOf(id) !== i)).toEqual([]);
  });

  it("has every entry in its overview, in order", () => {
    expect(entries.length).toBeGreaterThan(250);
    expect(rows.map((r) => r.id)).toEqual(entries);
  });

  it("names only entries that exist as the ones that hold today", () => {
    const named = rows.flatMap((r) => r.state.match(/D\d+/g) ?? []);
    expect(named.filter((id) => !entries.includes(id))).toEqual([]);
  });
});
