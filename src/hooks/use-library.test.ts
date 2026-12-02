import { describe, expect, it, vi } from "vitest";
import type { AddPathsResult } from "@/bindings";

// The hook module imports the Tauri bindings; describeAdded itself needs none of them.
vi.mock("@/bindings", () => ({ commands: {}, events: {}, VIDEO_EXTENSIONS: [] }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: vi.fn(), save: vi.fn() }));

const { describeAdded, describeReanalysed } = await import("./use-library");

const result = (fields: Partial<AddPathsResult>): AddPathsResult => ({
  added: 0,
  alreadyListed: 0,
  skipped: [],
  excludedFiles: 0,
  excludedFolders: 0,
  ...fields,
});

describe("describeAdded", () => {
  it("names added and already listed files", () => {
    expect(describeAdded(result({ added: 3, alreadyListed: 1 }))).toBe("Added 3 files. 1 file was already listed.");
    expect(describeAdded(result({ added: 1, alreadyListed: 2 }))).toBe("Added 1 file. 2 files were already listed.");
  });

  it("lists the paths that could not be read", () => {
    expect(
      describeAdded(
        result({ added: 2, skipped: [{ path: "D:\\System Volume Information", reason: "Access is denied." }] }),
      ),
    ).toBe("Added 2 files. 1 path could not be read: D:\\System Volume Information (Access is denied.)");
  });

  it("counts what the exclusions left out", () => {
    expect(describeAdded(result({ added: 4, excludedFiles: 2, excludedFolders: 1 }))).toBe(
      "Added 4 files. Left out by the exclusions: 2 files and 1 folder.",
    );
    expect(describeAdded(result({ excludedFiles: 1 }))).toBe("Left out by the exclusions: 1 file.");
  });

  it("says so when nothing was found", () => {
    expect(describeAdded(result({}))).toBe("No video files found.");
  });
});

describe("describeReanalysed", () => {
  it("counts the files analysed again", () => {
    expect(describeReanalysed(1, 1)).toBe("Re-analysing 1 file.");
    expect(describeReanalysed(3, 3)).toBe("Re-analysing 3 files.");
  });

  it("names the skipped files", () => {
    expect(describeReanalysed(2, 3)).toBe(
      "Re-analysing 2 files. 1 file was skipped: waiting for an analysis or not found.",
    );
  });

  it("says so when nothing is analysed again", () => {
    expect(describeReanalysed(0, 2)).toBe(
      "Nothing to re-analyse: the files wait for an analysis already or were not found.",
    );
  });
});

describe("describeSubtitlesAdded", () => {
  it("counts the added and names the failed with their reason", async () => {
    const { describeSubtitlesAdded } = await import("./use-library");
    expect(describeSubtitlesAdded({ added: 2, failed: [] })).toBe("Added 2 subtitles.");
    expect(
      describeSubtitlesAdded({
        added: 1,
        failed: [{ path: "D:\\Subs\\Film.de.srt", reason: "added already" }],
      }),
    ).toBe("Added 1 subtitle. Not added: Film.de.srt (added already)");
    expect(describeSubtitlesAdded({ added: 0, failed: [] })).toBe("No subtitles added.");
  });
});

describe("actions on several subtitles (D117)", () => {
  const ref = (name: string) => ({ path: `/v/${name}.mkv`, trackId: 1000, name, withoutVideo: false });

  it("names every failure, or for one subtitle its message alone", async () => {
    const { describeFailed } = await import("./use-library");
    expect(describeFailed("Removing", [{ item: ref("a.srt"), message: "It is busy." }], 1)).toBe("It is busy.");
    expect(
      describeFailed(
        "Removing",
        [
          { item: ref("a.srt"), message: "It is busy." },
          { item: ref("b.srt"), message: "Gone." },
        ],
        3,
      ),
    ).toBe("Removing failed for 2 of 3 subtitles: a.srt (It is busy.); b.srt (Gone.)");
  });

  it("says how many were restored", async () => {
    const { describeRestored } = await import("./use-library");
    expect(describeRestored(1)).toBe("Restored the subtitle as it was added.");
    expect(describeRestored(3)).toBe("Restored 3 subtitles as they were added.");
  });
});
