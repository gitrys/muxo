import { describe, expect, it, vi } from "vitest";

// The hook module imports the Tauri bindings; describeAdded itself needs none of them.
vi.mock("@/bindings", () => ({ commands: {}, events: {}, VIDEO_EXTENSIONS: [] }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: vi.fn() }));

const { describeAdded, describeReanalysed } = await import("./use-library");

describe("describeAdded", () => {
  it("names added and already listed files", () => {
    expect(describeAdded({ added: 3, alreadyListed: 1, skipped: [] })).toBe(
      "Added 3 files. 1 file was already listed.",
    );
    expect(describeAdded({ added: 1, alreadyListed: 2, skipped: [] })).toBe(
      "Added 1 file. 2 files were already listed.",
    );
  });

  it("lists the paths that could not be read", () => {
    expect(
      describeAdded({
        added: 2,
        alreadyListed: 0,
        skipped: [{ path: "D:\\System Volume Information", reason: "Access is denied." }],
      }),
    ).toBe("Added 2 files. 1 path could not be read: D:\\System Volume Information (Access is denied.)");
  });

  it("says so when nothing was found", () => {
    expect(describeAdded({ added: 0, alreadyListed: 0, skipped: [] })).toBe("No video files found.");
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
