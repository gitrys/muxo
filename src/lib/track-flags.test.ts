import { describe, expect, it } from "vitest";
import { FLAGS, FLAG_KEYS } from "./track-flags";

describe("FLAGS", () => {
  it("heads every column with its own short letter (D39)", () => {
    expect(FLAG_KEYS.map((key) => FLAGS[key].short)).toEqual(["D", "F", "HI", "C", "O", "E"]);
    expect(new Set(FLAG_KEYS.map((key) => FLAGS[key].short)).size).toBe(FLAG_KEYS.length);
  });
});
