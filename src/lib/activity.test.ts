import { describe, expect, it, vi } from "vitest";
import { JOB_KINDS, type Job_Serialize, type JobState } from "@/bindings";
import { activities, analysisStoppedNotice, tmdbStoppedNotice } from "./activity";

function job(id: number, kind: string, state: JobState, extra: Partial<Job_Serialize> = {}): Job_Serialize {
  return {
    id,
    kind,
    title: kind,
    subject: null,
    track: null,
    state,
    progress: null,
    message: null,
    error: null,
    outcome: null,
    attempts: 1,
    createdAt: id,
    updatedAt: id,
    ...extra,
  };
}

describe("activities", () => {
  it("is empty while nothing runs", () => {
    expect(activities([], null)).toEqual([]);
    expect(activities([job(1, JOB_KINDS.analysis, "succeeded"), job(2, JOB_KINDS.tmdbLookup, "failed")], null)).toEqual([]);
  });

  it("lists remux, analysis and TMDB lookup in this order, with progress and what Cancel stops", () => {
    const jobs = [
      job(9, JOB_KINDS.tmdbLookup, "queued"),
      job(8, JOB_KINDS.analysis, "running", { progress: 0.25, message: "Analysed 1 of 4 files" }),
      job(7, JOB_KINDS.remux, "queued", { subject: "b" }),
      job(6, JOB_KINDS.remux, "running", { subject: "a", progress: 0.5, message: "Muxing" }),
    ];
    // The batch as the backend counts it (D83); the remux jobs above are not counted here.
    const batch = { ended: 0, total: 2, progress: 0.25, running: 6, runningMessage: "Muxing", active: [7, 6], ids: [7, 6] };
    const shown = activities(jobs, batch);
    expect(shown.map((a) => a.key)).toEqual(["remux", "analysis", "tmdb"]);
    expect(shown[0]).toMatchObject({ label: "Remuxing 1 of 2 files", detail: "Muxing", progress: 0.25 });
    expect([...shown[0].cancel].sort()).toEqual([6, 7]);
    expect(shown[1]).toMatchObject({ detail: "Analysed 1 of 4 files", progress: 0.25, cancel: [8] });
    expect(shown[2]).toMatchObject({ detail: "Waiting…", progress: null, cancel: [9] });
  });

  it("shows the subtitles being saved as one part, after the others, with Cancel for all (D65)", () => {
    const jobs = [
      job(5, JOB_KINDS.subtitleExtract, "queued", { title: "Save subtitle track 4 of b.mkv" }),
      job(4, JOB_KINDS.subtitleExtract, "running", { title: "Save subtitle track 3 of a.mkv" }),
      job(3, JOB_KINDS.subtitleExtract, "succeeded"),
      job(2, JOB_KINDS.analysis, "running"),
    ];
    const parts = activities(jobs, null);
    expect(parts.map((part) => part.key)).toEqual(["analysis", "subtitles"]);
    expect(parts[1]).toEqual({
      key: "subtitles",
      label: "Saving 2 subtitles",
      detail: "Save subtitle track 3 of a.mkv",
      progress: null,
      cancel: [5, 4],
    });
  });

  it("shows silero being set up, also while it waits, and nothing once it is done (D70)", () => {
    const running = job(5, JOB_KINDS.sileroInstall, "running", {
      progress: 0.3,
      message: "Installing PyTorch (CPU)… torch",
    });
    expect(activities([running], null)).toEqual([
      {
        key: "silero",
        label: "Setting up silero",
        detail: "Installing PyTorch (CPU)… torch",
        progress: 0.3,
        cancel: [5],
      },
    ]);
    expect(activities([job(6, JOB_KINDS.sileroInstall, "queued")], null)[0]?.detail).toBe("Waiting…");
    expect(activities([job(7, JOB_KINDS.sileroInstall, "succeeded")], null)).toEqual([]);
  });

  it("looks only at the newest analysis", () => {
    const jobs = [job(5, JOB_KINDS.analysis, "succeeded"), job(4, JOB_KINDS.analysis, "running")];
    expect(activities(jobs, null)).toEqual([]);
  });
});

describe("notices of stopped work", () => {
  it("tells about a stopped analysis that left files, with Retry for that job", () => {
    const retry = vi.fn();
    const jobs = [job(3, JOB_KINDS.analysis, "failed", { error: "mkvmerge is missing." })];
    const notice = analysisStoppedNotice(jobs, 2, retry);
    expect(notice?.text).toBe("Analysis stopped: 2 files are not analysed. mkvmerge is missing.");
    notice?.action?.run();
    expect(retry).toHaveBeenCalledWith(3);
    // Nothing left to analyse, or the analysis runs again: no notice.
    expect(analysisStoppedNotice(jobs, 0, retry)).toBeNull();
    expect(analysisStoppedNotice([job(4, JOB_KINDS.analysis, "queued"), ...jobs], 2, retry)).toBeNull();
  });

  it("gives each stopped job its own key, so a new failure shows again", () => {
    const first = analysisStoppedNotice([job(3, JOB_KINDS.analysis, "cancelled")], 1, () => {});
    const next = analysisStoppedNotice([job(5, JOB_KINDS.analysis, "cancelled")], 1, () => {});
    expect(first?.key).not.toBe(next?.key);
  });

  it("tells about a failed or interrupted TMDB lookup, not about a cancelled one", () => {
    const failed = tmdbStoppedNotice([job(2, JOB_KINDS.tmdbLookup, "failed", { error: "The key was rejected." })], () => {});
    expect(failed?.text).toContain("The key was rejected.");
    expect(tmdbStoppedNotice([job(2, JOB_KINDS.tmdbLookup, "interrupted")], () => {})).not.toBeNull();
    expect(tmdbStoppedNotice([job(2, JOB_KINDS.tmdbLookup, "cancelled")], () => {})).toBeNull();
  });
});
