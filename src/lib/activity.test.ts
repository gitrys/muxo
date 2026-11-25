import { describe, expect, it, vi } from "vitest";
import type { Activity_Serialize, WorkView_Serialize } from "@/bindings";
import { activities, analysisStoppedNotice, tmdbStoppedNotice } from "./activity";
import { EMPTY_WORK_VIEW } from "./work";

// What runs and what stopped is the backend's (D83, D84, `work.rs` tests); here only the words.
function view(extra: Partial<WorkView_Serialize> = {}): WorkView_Serialize {
  return { ...EMPTY_WORK_VIEW, ...extra };
}

function activity(kind: Activity_Serialize["kind"], extra: Partial<Activity_Serialize> = {}): Activity_Serialize {
  return { kind, count: 1, job: 1, queued: false, title: kind, message: null, progress: null, cancel: [1], ...extra };
}

describe("activities", () => {
  it("is empty while nothing runs", () => {
    expect(activities(view())).toEqual([]);
  });

  it("puts the remux batch first, then the backend's activities", () => {
    const batch = { ended: 0, total: 2, progress: 0.25, running: 6, runningMessage: "Muxing", active: [7, 6], ids: [7, 6] };
    const shown = activities(
      view({
        batch,
        activities: [
          activity("analysis", { job: 8, progress: 0.25, message: "Analysed 1 of 4 files", cancel: [8] }),
          activity("tmdb", { job: 9, queued: true, cancel: [9] }),
        ],
      }),
    );
    expect(shown.map((a) => a.key)).toEqual(["remux", "analysis", "tmdb"]);
    expect(shown[0]).toMatchObject({ label: "Remuxing 1 of 2 files", detail: "Muxing", progress: 0.25, cancel: [7, 6] });
    expect(shown[1]).toMatchObject({ label: "Analysis", detail: "Analysed 1 of 4 files", progress: 0.25, cancel: [8] });
    expect(shown[2]).toMatchObject({ label: "TMDB lookup", detail: "Waiting…", progress: null, cancel: [9] });
  });

  it("names saved subtitles and syncs by count, shown by the running one (D65, D68)", () => {
    const [saving, syncing] = activities(
      view({
        activities: [
          activity("subtitles", { count: 2, title: "Save subtitle track 3 of a.mkv", cancel: [5, 4] }),
          activity("sync", { count: 1, title: "Sync a.srt", message: "Syncing with alass… 40 %", progress: 0.4 }),
        ],
      }),
    );
    expect(saving).toEqual({
      key: "subtitles",
      label: "Saving 2 subtitles",
      detail: "Save subtitle track 3 of a.mkv",
      progress: null,
      cancel: [5, 4],
    });
    expect(syncing).toMatchObject({ label: "Syncing a subtitle", detail: "Syncing with alass… 40 %", progress: 0.4 });
  });

  it("shows silero being set up, also while it waits (D70)", () => {
    const [silero] = activities(view({ activities: [activity("silero", { queued: true })] }));
    expect(silero).toMatchObject({ key: "silero", label: "Setting up silero", detail: "Waiting…" });
  });
});

describe("notices of stopped work", () => {
  it("tells about a stopped analysis that left files, with Retry for that job", () => {
    const retry = vi.fn();
    const stopped = view({
      analysisStopped: { job: 3, state: "failed", error: "mkvmerge is missing." },
      pending: 2,
    });
    const notice = analysisStoppedNotice(stopped, retry);
    expect(notice?.text).toBe("Analysis stopped: 2 files are not analysed. mkvmerge is missing.");
    notice?.action?.run();
    expect(retry).toHaveBeenCalledWith(3);
    expect(analysisStoppedNotice(view(), retry)).toBeNull();
  });

  it("gives each stopped job its own key, so a new failure shows again", () => {
    const of = (job: number) =>
      analysisStoppedNotice(view({ analysisStopped: { job, state: "cancelled", error: null }, pending: 1 }), () => {});
    expect(of(3)?.key).not.toBe(of(5)?.key);
  });

  it("tells about a stopped TMDB lookup with its reason", () => {
    const failed = tmdbStoppedNotice(
      view({ tmdbStopped: { job: 2, state: "failed", error: "The key was rejected." } }),
      () => {},
    );
    expect(failed?.text).toContain("The key was rejected.");
    expect(tmdbStoppedNotice(view(), () => {})).toBeNull();
  });
});
