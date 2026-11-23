import { describe, expect, it } from "vitest";
import { listStatus, type ListCounts } from "./list-status";

const base: ListCounts = {
  total: 420,
  shown: 420,
  searching: false,
  onlyReview: false,
  selected: 0,
  done: 0,
  showDone: false,
};

describe("listStatus", () => {
  it("names the files of the list", () => {
    expect(listStatus(base)).toBe("420 files");
    expect(listStatus({ ...base, total: 1, shown: 1 })).toBe("1 file");
    expect(listStatus({ ...base, total: 0, shown: 0 })).toBe("No files");
  });

  it("says how many a search shows", () => {
    expect(listStatus({ ...base, searching: true, shown: 12 })).toBe("12 of 420 files");
  });

  it("says how many need review while only those show", () => {
    expect(listStatus({ ...base, onlyReview: true, shown: 3 })).toBe("3 need review");
    expect(listStatus({ ...base, onlyReview: true, shown: 1 })).toBe("1 needs review");
  });

  it("adds the selection and the done files", () => {
    expect(listStatus({ ...base, selected: 1 })).toBe("420 files");
    expect(listStatus({ ...base, selected: 2, done: 3 })).toBe("420 files · 2 selected · 3 done hidden");
    expect(listStatus({ ...base, done: 3, showDone: true })).toBe("420 files · 3 done");
  });
});
