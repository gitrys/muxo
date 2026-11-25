import { describe, expect, it } from "vitest";
import { JOB_KINDS, type Job_Serialize, type JobState, type LibraryFile_Serialize, type Track_Serialize } from "@/bindings";
import { entryStatus, sidebarStatus, type SidebarStatus } from "./sidebar-status";

const statusText = (status: SidebarStatus, entry: { kind: string; path: string; name: string }) =>
  entryStatus(status, entry)?.text ?? null;

function job(id: number, subject: string, state: JobState, kind: string = JOB_KINDS.remux): Job_Serialize {
  return {
    id,
    kind,
    title: subject,
    subject,
    track: null,
    state,
    progress: null,
    message: null,
    error: null,
    outcome: null,
    attempts: 1,
    createdAt: id,
    updatedAt: id,
  };
}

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
  };
}

const remuxed = { output: "out.mkv", atMs: 1, warnings: null, inPlace: false };
const video = (path: string) => ({ kind: "video", path, name: path });

describe("sidebarStatus", () => {
  it("marks listed videos and the done ones", () => {
    const status = sidebarStatus([file("D:/a.mkv"), file("D:/b.mkv", { remuxed })], []);
    expect(statusText(status, video("D:/a.mkv"))).toBe("In the file list");
    expect(statusText(status, video("D:/b.mkv"))).toBe("Remuxed");
    expect(statusText(status, video("D:/c.mkv"))).toBeNull();
  });

  it("keeps a done file done after it left the list, while its job is kept", () => {
    const jobs = [job(2, "D:/gone.mkv", "succeeded"), job(1, "D:/edited.mkv", "succeeded", JOB_KINDS.quickEdit)];
    const status = sidebarStatus([], jobs);
    expect(statusText(status, video("D:/gone.mkv"))).toBe("Remuxed");
    expect(statusText(status, video("D:/edited.mkv"))).toBe("Edited in place");
    // A failed last try is not done.
    expect(statusText(sidebarStatus([], [job(3, "D:/x.mkv", "failed")]), video("D:/x.mkv"))).toBeNull();
  });

  it("does not count a file in a new remux as done", () => {
    const status = sidebarStatus([file("D:/b.mkv", { remuxed })], [job(5, "D:/b.mkv", "running")]);
    expect(statusText(status, video("D:/b.mkv"))).toBe("In the file list");
  });

  it("names every file an added subtitle went to, by its name without case", () => {
    const status = sidebarStatus(
      [
        file("D:/a.mkv", { title: "Film A", added: ["Film.de.srt"] }),
        file("D:/b.mkv", { added: ["film.DE.srt"] }),
      ],
      [],
    );
    expect(statusText(status, { kind: "subtitle", path: "D:/x/FILM.de.srt", name: "FILM.de.srt" })).toBe(
      "Already added to Film A, D:/b.mkv",
    );
    expect(statusText(status, { kind: "subtitle", path: "D:/x/other.srt", name: "other.srt" })).toBeNull();
  });
});
