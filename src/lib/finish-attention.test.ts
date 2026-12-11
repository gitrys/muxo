import { describe, expect, it } from "vitest";
import type { Job_Serialize } from "@/bindings";
import { anyActive, endText, jobsEnded } from "./finish-attention";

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

describe("the text of the desktop notification (D213)", () => {
  const ended = (id: number, state: Job_Serialize["state"]) => ({ id, state }) as Job_Serialize;
  it("counts only the jobs of this run, and names failures", () => {
    const jobs = [ended(1, "succeeded"), ended(2, "failed"), ended(3, "succeeded"), ended(9, "failed")];
    expect(endText(new Set([1, 2, 3]), jobs)).toEqual({
      title: "Muxo: jobs ended, some failed",
      body: "2 jobs done, 1 failed.",
    });
    expect(endText(new Set([1]), jobs)).toEqual({ title: "Muxo: all jobs are done", body: "1 job done." });
  });
});
