import { describe, expect, it } from "vitest";
import { afterJobsLabel, countdownTitle, secondsLeft } from "./power";

describe("power", () => {
  it("counts whole seconds up and stops at 0", () => {
    expect(secondsLeft(60_000, 0)).toBe(60);
    expect(secondsLeft(60_000, 100)).toBe(60);
    expect(secondsLeft(60_000, 59_001)).toBe(1);
    expect(secondsLeft(60_000, 60_000)).toBe(0);
    expect(secondsLeft(60_000, 70_000)).toBe(0);
  });

  it("names each action", () => {
    expect(afterJobsLabel("shutDown")).toBe("Shut down");
    expect(countdownTitle("shutDown", 42)).toBe("Shutting down in 42 s");
    expect(countdownTitle("hibernate", 1)).toBe("Hibernating in 1 s");
    expect(countdownTitle("sleep", 5)).toBe("Going to sleep in 5 s");
  });
});
