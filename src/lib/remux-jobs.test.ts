import { describe, expect, it } from "vitest";
import {
  remuxButtonText,
  outputDirDialogStart,
  describeQuickEditStarted,
  describeRemuxStarted,
} from "./remux-jobs";

describe("remux start message", () => {
  it("says what was queued and what was skipped", () => {
    expect(describeRemuxStarted({ queued: 2, skipped: [] })).toBe("Remuxing 2 files.");
    expect(describeRemuxStarted({ queued: 1, skipped: [{ name: "b.mkv", reason: "not analysed yet" }] })).toBe(
      "Remuxing 1 file. 1 skipped: b.mkv (not analysed yet).",
    );
    expect(describeRemuxStarted({ queued: 0, skipped: [] })).toBe("No file is ready to remux.");
  });
});

describe("quick edit", () => {
  it("says what was queued and what was skipped", () => {
    expect(describeQuickEditStarted({ queued: 1, skipped: [] })).toBe("Editing 1 file in place.");
    expect(
      describeQuickEditStarted({ queued: 0, skipped: [{ name: "b.mkv", reason: "tracks are removed, which needs a remux" }] }),
    ).toBe("1 skipped: b.mkv (tracks are removed, which needs a remux).");
  });
});

describe("output folder dialog", () => {
  it("starts in the output folder, else next to the file", () => {
    expect(outputDirDialogStart("E:\\out", "D:\\films\\a.mkv")).toBe("E:\\out");
    expect(outputDirDialogStart(null, "D:\\films\\a.mkv")).toBe("D:\\films");
    expect(outputDirDialogStart(null, "D:\\a.mkv")).toBe("D:\\");
    expect(outputDirDialogStart(null, "/home/me/films/a.mkv")).toBe("/home/me/films");
    expect(outputDirDialogStart(null, "a.mkv")).toBeUndefined();
    expect(outputDirDialogStart(null, null)).toBeUndefined();
  });
});

describe("remux button", () => {
  it("names what it takes: selection, season, series, all or ready (D126)", () => {
    expect(remuxButtonText(3, "selected")).toBe("Remux 3 selected");
    expect(remuxButtonText(8, "season")).toBe("Remux 8 in season");
    expect(remuxButtonText(20, "series")).toBe("Remux 20 in series");
    expect(remuxButtonText(26, "all")).toBe("Remux all 26 ready");
    expect(remuxButtonText(26, "ready")).toBe("Remux 26 ready");
    expect(remuxButtonText(0, "season")).toBe("Nothing to remux");
  });
});
