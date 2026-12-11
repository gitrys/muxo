import { describe, expect, it } from "vitest";
import { flagColumns, SHOWN_FLAGS, tableColumns, tableMinWidth } from "./track-columns";

// One list builds the grid and the least width (ta05 D14, D206): they must agree.
const remsOf = (grid: string) =>
  grid.split(" ").map((part) => Number(/([\d.]+)rem/.exec(part.replace(/^minmax\(/, ""))?.[1] ?? NaN));

describe("track columns", () => {
  it.each(["letters", "words"] as const)("the least width is the columns, their gaps and the padding (%s)", (style) => {
    const columns = remsOf(tableColumns(style));
    expect(columns.every(Number.isFinite)).toBe(true);
    const sum = columns.reduce((a, b) => a + b, 0) + (columns.length - 1) * 0.5 + 2;
    expect(tableMinWidth(style)).toBe(`${sum}rem`);
  });

  it("has a flag place per shown flag, and no Enabled (W1)", () => {
    expect(SHOWN_FLAGS).not.toContain("enabled");
    expect(flagColumns("words").gridTemplateColumns.split(" ")).toHaveLength(SHOWN_FLAGS.length);
    expect(flagColumns("letters").gridTemplateColumns).toBe(`repeat(${SHOWN_FLAGS.length},1rem)`);
  });
});
