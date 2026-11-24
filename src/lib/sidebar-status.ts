import type { Job_Serialize, LibraryFile_Serialize } from "@/bindings";
import { isQuickEdit, latestRemuxJobs, remuxOf } from "./remux-jobs";

/**
 * What the folder sidebar shows beside a video (D55): in the file list, or done (remuxed or
 * edited in place).
 */
export type VideoStatus = { kind: "listed" } | { kind: "done"; inPlace: boolean };

/** The status of the sidebar's entries, made once from the file list and the jobs. */
export type SidebarStatus = {
  /** By the video's full path. */
  videos: ReadonlyMap<string, VideoStatus>;
  /** By the lower-cased name of an added subtitle file: the titles of the files it went to. */
  subtitles: ReadonlyMap<string, readonly string[]>;
};

/**
 * Videos in the list are "listed", or "done" once remuxed and not in a remux again (as the file
 * list counts them, Inventar 1.4). A file taken out of the list ("Clear done") stays "done" while
 * its last successful remux or Quick-Edit job is kept (the newest 200 jobs, D36). Added subtitles
 * are found by their file name, without case, as in the old app.
 */
export function sidebarStatus(files: readonly LibraryFile_Serialize[], jobs: Job_Serialize[]): SidebarStatus {
  const latest = latestRemuxJobs(jobs);
  const videos = new Map<string, VideoStatus>();
  const subtitles = new Map<string, string[]>();

  for (const [path, job] of latest) {
    if (job.state === "succeeded") videos.set(path, { kind: "done", inPlace: isQuickEdit(job) });
  }
  for (const file of files) {
    const remux = remuxOf(file, latest.get(file.path));
    videos.set(
      file.path,
      remux?.kind === "done" ? { kind: "done", inPlace: remux.remuxed.inPlace } : { kind: "listed" },
    );
    if (file.status.status !== "ready") continue;
    const title = file.title.title || file.name;
    for (const track of file.status.tracks) {
      if (!track.external) continue;
      const key = track.external.fileName.toLowerCase();
      const titles = subtitles.get(key) ?? [];
      if (!titles.includes(title)) titles.push(title);
      subtitles.set(key, titles);
    }
  }
  return { videos, subtitles };
}

/** What a sidebar row shows: which mark, and its text for the tooltip and accessible name. */
export type EntryStatus = { kind: "listed" | "done" | "added"; text: string };

/** The mark of an entry; null without one (folders, other files, nothing known). */
export function entryStatus(
  status: SidebarStatus,
  entry: { kind: string; path: string; name: string },
): EntryStatus | null {
  if (entry.kind === "video") {
    const video = status.videos.get(entry.path);
    if (!video) return null;
    if (video.kind === "listed") return { kind: "listed", text: "In the file list" };
    return { kind: "done", text: video.inPlace ? "Edited in place" : "Remuxed" };
  }
  if (entry.kind === "subtitle") {
    const titles = status.subtitles.get(entry.name.toLowerCase());
    return titles ? { kind: "added", text: `Already added to ${titles.join(", ")}` } : null;
  }
  return null;
}
