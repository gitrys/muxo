import { describe, expect, it } from "vitest";
import type { LibraryFile_Serialize, Track_Serialize, WorkFile_Serialize } from "@/bindings";
import { entryStatus, sidebarStatus, type SidebarStatus } from "./sidebar-status";
import { EMPTY_WORK_VIEW, workFrom } from "./work";

const statusText = (status: SidebarStatus, entry: { kind: string; path: string; name: string }) =>
  entryStatus(status, entry)?.text ?? null;

function file(
  path: string,
  extra: { remuxed?: LibraryFile_Serialize["remuxed"]; title?: string; added?: string[] } = {},
): LibraryFile_Serialize {
  const tracks = (extra.added ?? []).map(
    (name, i) =>
      ({
        id: 1000 + i,
        kind: "subtitles",
        codec: "SubRip/SRT",
        flags: {},
        external: { path: `copy-${i}.srt`, fileName: name, sourceId: 0, charset: null, missing: false },
      }) as unknown as Track_Serialize,
  );
  return {
    path,
    name: path,
    status: extra.added
      ? ({ status: "ready", tracks, proposal: {} } as unknown as LibraryFile_Serialize["status"])
      : { status: "pending" },
    series: null,
    originalLanguage: null,
    seriesLanguage: null,
    notice: null,
    remuxed: extra.remuxed ?? null,
    tmdb: null,
    seriesTmdb: null,
    title: { title: extra.title ?? "", year: null },
    size: null,
    facts: { needsReview: false, tmdbUncertain: false, original: null, syncAudio: null, subtitles: [] },
  };
}

const remuxed = { output: "out.mkv", atMs: 1, warnings: null, inPlace: false };
const video = (path: string) => ({ kind: "video", path, name: path });

describe("sidebarStatus", () => {
  // Where the files stand comes from the backend (D83); here only how the sidebar shows it.
  const view = (files: WorkFile_Serialize[]) => workFrom({ ...EMPTY_WORK_VIEW, files });
  const done = (path: string, inPlace = false): WorkFile_Serialize => ({
    path,
    work: { state: "done", inPlace, record: inPlace ? null : remuxed },
  });

  it("marks listed videos and the done ones", () => {
    const status = sidebarStatus([], view([done("D:/b.mkv")]), [file("D:/a.mkv"), file("D:/b.mkv", { remuxed })]);
    expect(statusText(status, video("D:/a.mkv"))).toBe("In the file list");
    expect(statusText(status, video("D:/b.mkv"))).toBe("Remuxed");
    expect(statusText(status, video("D:/c.mkv"))).toBeNull();
  });

  it("keeps a file the backend calls done done after it left the list", () => {
    const status = sidebarStatus([], view([done("D:/gone.mkv"), done("D:/edited.mkv", true)]), []);
    expect(statusText(status, video("D:/gone.mkv"))).toBe("Remuxed");
    expect(statusText(status, video("D:/edited.mkv"))).toBe("Edited in place");
  });

  it("does not count a file in a new remux as done", () => {
    const running: WorkFile_Serialize = {
      path: "D:/b.mkv",
      work: { state: "running", job: 5, kind: "remux", progress: null, message: null },
    };
    const status = sidebarStatus([], view([running]), [file("D:/b.mkv", { remuxed })]);
    expect(statusText(status, video("D:/b.mkv"))).toBe("In the file list");
  });

  it("names every file an added subtitle went to, by its name without case", () => {
    // The backend matched the names (D84, `facts.rs` tests); the sidebar looks the entry up without case.
    const status = sidebarStatus([{ nameKey: "film.de.srt", titles: ["Film A", "D:/b.mkv"] }], view([]), []);
    expect(statusText(status, { kind: "subtitle", path: "D:/x/FILM.de.srt", name: "FILM.de.srt" })).toBe(
      "Already added to Film A, D:/b.mkv",
    );
    expect(statusText(status, { kind: "subtitle", path: "D:/x/other.srt", name: "other.srt" })).toBeNull();
  });
});
