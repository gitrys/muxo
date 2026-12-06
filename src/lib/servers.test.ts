import { describe, expect, it } from "vitest";
import { clockOf, keepOnLabel, minutesOf, NEW_SERVER, overallState, toggleDay } from "./servers";

describe("overallState", () => {
  it("sums up the servers for the header button", () => {
    expect(overallState([])).toBe("none");
    expect(overallState(["online", "checking"])).toBe("checking");
    expect(overallState(["online", "online"])).toBe("online");
    expect(overallState(["offline"])).toBe("offline");
    expect(overallState(["online", "offline"])).toBe("mixed");
  });
});

describe("keep-on times (D165)", () => {
  it("turns minutes into clock times and back", () => {
    expect(clockOf(0)).toBe("00:00");
    expect(clockOf(125)).toBe("02:05");
    expect(clockOf(1439)).toBe("23:59");
    expect(minutesOf("02:05")).toBe(125);
    expect(minutesOf("23:59")).toBe(1439);
    expect(minutesOf("")).toBeNull();
    expect(minutesOf("24:00")).toBeNull();
    expect(minutesOf("7:30")).toBeNull();
  });

  it("switches days in order", () => {
    expect(toggleDay([1, 5], 3)).toEqual([1, 3, 5]);
    expect(toggleDay([1, 3, 5], 3)).toEqual([1, 5]);
    expect(toggleDay([], 7)).toEqual([7]);
  });

  it("words a time as the backend does", () => {
    expect(keepOnLabel({ days: [1], from: 120, to: 360 })).toBe("Mon 02:00–06:00");
    expect(keepOnLabel({ days: [4, 1], from: 1380, to: 65 })).toBe("Mon, Thu 23:00–01:05");
  });

  it("starts a new server without keep-on times", () => {
    expect(NEW_SERVER.keepOn).toEqual([]);
  });
});
