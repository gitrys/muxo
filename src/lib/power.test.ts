import { describe, expect, it } from "vitest";
import type { PowerOffers } from "@/bindings";
import { afterJobsLabel, countdownTitle, offerNote, offerOf, secondsLeft } from "./power";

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

  it("tells what the system does not offer", () => {
    const offers: PowerOffers = {
      shutDown: { state: "available" },
      hibernate: { state: "unavailable", reason: "Hibernation is turned off" },
      sleep: { state: "askFirst" },
    };
    expect(offerOf(offers, "nothing")).toBeNull();
    expect(offerOf(null, "sleep")).toBeNull();
    expect(offerNote(offerOf(offers, "shutDown"))).toBeNull();
    expect(offerNote(offerOf(offers, "hibernate"))).toEqual({ blocked: true, text: "Hibernation is turned off" });
    expect(offerNote(offerOf(offers, "sleep"))?.blocked).toBe(false);
    expect(offerNote({ state: "unknown", reason: "no busctl" })).toEqual({
      blocked: false,
      text: "Muxo could not ask the system: no busctl",
    });
  });
});
