import { describe, expect, it } from "vitest";
import { describeStepped } from "./history";
import { describeQuickEditStarted, describeRemuxStarted } from "./remux-jobs";
import { describeApplied } from "./same-tracks";
import { type ListJoin, shortMessage } from "./short-list";

const names = (n: number) => Array.from({ length: n }, (_, i) => `f${i + 1}`);

describe("shortMessage (D223)", () => {
  it("names up to three and counts the rest; the full text names all", () => {
    const message = (n: number) => shortMessage((join) => `Left out: ${join(names(n))}.`);
    expect(message(1).text).toBe("Left out: f1.");
    expect(message(3).text).toBe("Left out: f1; f2; f3.");
    expect(message(4)).toEqual({ text: "Left out: f1; f2; f3; and 1 more.", full: "Left out: f1; f2; f3; f4." });
    expect(message(41).text).toBe("Left out: f1; f2; f3; and 38 more.");
    expect(message(41).full).toContain("; f41.");
  });

  it("keeps every message about skipped files short, with the count of all", () => {
    const skipped = names(41).map((name) => ({ name, path: `/s/${name}`, reason: "busy" }));
    const messages: ((join: ListJoin) => string)[] = [
      (join) => describeRemuxStarted({ queued: 2, skipped }, join),
      (join) => describeQuickEditStarted({ queued: 2, skipped }, join),
      (join) => describeApplied({ applied: 1, skipped }, 1, join),
      (join) => describeStepped({ label: "Change", paths: [], skipped }, "undo", join),
    ];
    for (const describe of messages) {
      const { text, full } = shortMessage(describe);
      expect(text).toContain("f3 (busy); and 38 more");
      expect(text).not.toContain("f4 ");
      expect(full).toContain("f41 (busy)");
    }
  });
});
