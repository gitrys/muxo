import { describe, expect, it } from "vitest";
import { overallState } from "./servers";

describe("overallState", () => {
  it("sums up the servers for the header button", () => {
    expect(overallState([])).toBe("none");
    expect(overallState(["online", "checking"])).toBe("checking");
    expect(overallState(["online", "online"])).toBe("online");
    expect(overallState(["offline"])).toBe("offline");
    expect(overallState(["online", "offline"])).toBe("mixed");
  });
});
