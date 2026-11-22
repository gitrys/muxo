import { describe, expect, it } from "vitest";
import { isDark } from "./theme";

describe("theme", () => {
  it("is dark when chosen, or when the system is dark and the system decides", () => {
    expect(isDark("dark", false)).toBe(true);
    expect(isDark("light", true)).toBe(false);
    expect(isDark("system", true)).toBe(true);
    expect(isDark("system", false)).toBe(false);
  });
});
