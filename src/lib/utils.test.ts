import { describe, expect, it } from "vitest";
import { cn } from "./utils";

describe("cn", () => {
  it("lets rounded-pill replace other radius classes and the other way round", () => {
    expect(cn("rounded-md", "rounded-pill")).toBe("rounded-pill");
    expect(cn("rounded-pill", "rounded-md")).toBe("rounded-md");
  });

  it("treats text-2xs as a font size, not as a text colour", () => {
    expect(cn("text-sm", "text-2xs")).toBe("text-2xs");
    expect(cn("text-2xs", "text-muted-foreground")).toBe("text-2xs text-muted-foreground");
  });

  it("drops falsy values", () => {
    expect(cn("px-2", false, undefined, "py-1")).toBe("px-2 py-1");
  });
});
