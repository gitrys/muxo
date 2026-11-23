import { describe, expect, it } from "vitest";
import { listStatus, totalBytes, type ListCounts } from "./list-status";

const base: ListCounts = {
  total: 420,
  shown: 420,
  searching: false,
  filtered: false,
  selected: 0,
  done: 0,
  showDone: false,
  bytes: 0,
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

  it("says how many a quick filter shows", () => {
    expect(listStatus({ ...base, filtered: true, shown: 3 })).toBe("3 of 420 files");
  });

  it("adds the selection and the done files", () => {
    expect(listStatus({ ...base, selected: 1 })).toBe("420 files");
    expect(listStatus({ ...base, selected: 2, done: 3 })).toBe("420 files · 2 selected · 3 done hidden");
    expect(listStatus({ ...base, done: 3, showDone: true })).toBe("420 files · 3 done");
  });

  it("adds the size of the files counted, once known", () => {
    const gb = 1024 ** 3;
    expect(listStatus({ ...base, bytes: 12.4 * gb })).toBe("420 files · 12.4 GB");
    expect(listStatus({ ...base, filtered: true, shown: 3, bytes: 4.1 * gb, selected: 2 })).toBe(
      "3 of 420 files · 4.1 GB · 2 selected",
    );
    expect(totalBytes([{ size: 100 }, { size: null }, {}, { size: 24 }])).toBe(124);
  });
});
