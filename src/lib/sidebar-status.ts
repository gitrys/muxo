import type { AddedSubtitle, LibraryFile_Serialize } from "@/bindings";
import type { Work } from "./work";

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
 * Videos in the list are "listed", or "done" as the backend says (D83), also after they left the
 * list. Added subtitles come from the backend by their name without case (D84).
 */
export function sidebarStatus(
  added: readonly AddedSubtitle[],
  work: Work,
  files: readonly LibraryFile_Serialize[],
): SidebarStatus {
  const videos = new Map<string, VideoStatus>();
  for (const { path, work: state } of work.view.files) {
    if (state.state === "done") videos.set(path, { kind: "done", inPlace: state.inPlace });
  }
  for (const file of files) {
    if (!videos.has(file.path)) videos.set(file.path, { kind: "listed" });
  }
  const subtitles = new Map(added.map((entry) => [entry.nameKey, entry.titles]));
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
