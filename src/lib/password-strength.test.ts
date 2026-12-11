import { describe, expect, it } from "vitest";
import { passwordBits, strengthOf } from "./password-strength";

describe("password strength (D214)", () => {
  it("grows with length and kinds of characters", () => {
    expect(passwordBits("")).toBe(0);
    expect(passwordBits("aaaaaaaaaaaa")).toBeLessThan(5);
    expect(passwordBits("abcdefghijkl")).toBe(56);
    expect(passwordBits("Abcdefghij1!")).toBeGreaterThan(passwordBits("abcdefghijkl"));
    expect(strengthOf(passwordBits("abcdefgh"))).toBe("weak");
    expect(strengthOf(passwordBits("abcdefghijkl"))).toBe("fair");
    expect(strengthOf(passwordBits("correct horse battery staple"))).toBe("strong");
  });
});
