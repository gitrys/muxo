import { describe, expect, it } from "vitest";
import type { Job_Serialize } from "@/bindings";
import { anyActive, jobsEnded } from "./finish-attention";

const job = (state: Job_Serialize["state"]) => ({ state }) as Job_Serialize;

describe("the end of the jobs (W10, D210)", () => {
  it("ends when the last waiting or running job is done", () => {
    expect(jobsEnded(true, [job("succeeded"), job("failed")])).toBe(true);
    expect(jobsEnded(true, [job("succeeded"), job("queued")])).toBe(false);
    expect(jobsEnded(false, [job("succeeded")])).toBe(false);
    // The first snapshot ends nothing.
    expect(jobsEnded(null, [job("succeeded")])).toBe(false);
    expect(anyActive([job("running")])).toBe(true);
  });
});
