import { describe, expect, it } from "vitest";
import { EMPTY_WORK_VIEW, isLocked, workFrom } from "./work";

describe("work state (D83)", () => {
  it("looks files up as the backend sent them, nothing more", () => {
    const work = workFrom({
      ...EMPTY_WORK_VIEW,
      files: [
        { path: "/a", work: { state: "waiting", job: 1, kind: "remux" } },
        { path: "/b", work: { state: "running", job: 2, kind: "quickEdit", progress: null, message: null } },
        { path: "/c", work: { state: "failed", job: 3, kind: "remux", interrupted: false, error: "disk full" } },
        { path: "/d", work: { state: "done", inPlace: false, record: null } },
      ],
      actions: [
        { path: "/e", actions: { remux: true, reanalyse: true, revert: false, addSubtitle: true, reveal: true, quickEdit: null } },
        { path: "/a", actions: { remux: false, reanalyse: false, revert: false, addSubtitle: false, reveal: true, quickEdit: { reason: "busy" } } },
      ],
    });
    expect(work.of("/c")?.state).toBe("failed");
    expect(work.of("/x")).toBeUndefined();
    expect(["/a", "/b", "/c", "/d", "/x"].map(work.locked)).toEqual([true, true, false, false, false]);
    expect(work.quickEditable("/e")).toBe(true);
    expect(work.quickEditable("/a")).toBe(false);
    expect(work.actions("/a")?.reveal).toBe(true);
    expect(work.quickEditable("/x")).toBe(false);
    expect(isLocked(undefined)).toBe(false);
  });
});
