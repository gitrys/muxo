import { renderHook } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { JOB_KINDS, type Job_Serialize } from "@/bindings";
import { showToast } from "@/lib/toasts";
import { useJobFailed } from "./use-job-failed";

vi.mock("@/lib/toasts", () => ({ showToast: vi.fn() }));

function job(state: Job_Serialize["state"], extra: Partial<Job_Serialize> = {}): Job_Serialize {
  return {
    id: 7,
    kind: JOB_KINDS.remux,
    title: "Remux film.mkv",
    subject: "/m/film.mkv",
    track: null,
    state,
    progress: null,
    message: null,
    error: null,
    outcome: null,
    attempts: 1,
    createdAt: 0,
    updatedAt: 0,
    ...extra,
  };
}

beforeEach(() => vi.mocked(showToast).mockReset());

// D193 addendum: a failure gets a toast besides its card; a success stays in the center only.
describe("useJobFailed", () => {
  it("shows a warning with Retry once when a running job fails", () => {
    const onRetry = vi.fn();
    const { rerender } = renderHook(({ jobs }) => useJobFailed(jobs, [], onRetry), {
      initialProps: { jobs: [job("running")] },
    });
    rerender({ jobs: [job("failed", { error: "Disk full." })] });
    rerender({ jobs: [job("failed", { error: "Disk full." })] });
    expect(showToast).toHaveBeenCalledTimes(1);
    const [text, tone, action] = vi.mocked(showToast).mock.calls[0] ?? [];
    expect(text).toBe("Remux film.mkv failed: Disk full.");
    expect(tone).toBe("warning");
    action?.run();
    expect(onRetry).toHaveBeenCalledWith(7);
  });

  it("shows nothing for a success or for a failure from before the start", () => {
    const { rerender } = renderHook(({ jobs }) => useJobFailed(jobs, [], vi.fn()), {
      initialProps: { jobs: [job("running"), job("failed", { id: 8 })] },
    });
    rerender({ jobs: [job("succeeded"), job("failed", { id: 8 })] });
    expect(showToast).not.toHaveBeenCalled();
  });

  it("waits for the first snapshot before it compares (D203)", () => {
    const { rerender } = renderHook(({ jobs }: { jobs: Job_Serialize[] | null }) => useJobFailed(jobs, [], vi.fn()), {
      initialProps: { jobs: null as Job_Serialize[] | null },
    });
    rerender({ jobs: [job("failed", { id: 8 })] });
    expect(showToast).not.toHaveBeenCalled();
  });

  // JobsChanged comes bundled (D203): a job can be seen first when it has failed already.
  it("shows a job that failed before it was ever seen running, and a retry that failed again", () => {
    const { rerender } = renderHook(({ jobs }) => useJobFailed(jobs, [], vi.fn()), {
      initialProps: { jobs: [] as Job_Serialize[] },
    });
    rerender({ jobs: [job("failed", { error: "No mkvmerge." })] });
    expect(showToast).toHaveBeenCalledTimes(1);
    rerender({ jobs: [job("failed", { error: "No mkvmerge.", attempts: 2, updatedAt: 5 })] });
    expect(showToast).toHaveBeenCalledTimes(2);
  });
});
