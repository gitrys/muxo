import { afterEach, describe, expect, it, vi } from "vitest";
import type { EntryKind, FolderEntry } from "@/bindings";
import {
  ancestorPaths,
  breadcrumb,
  cacheLook,
  cachedLook,
  childPath,
  clampWidth,
  createRequestGate,
  extensionLabel,
  favoriteInitials,
  formatSize,
  initialSidebar,
  keepsEditing,
  parentPath,
  splitForMiddleTruncation,
  trashMessage,
  typeAheadIndex,
  visibleEntries,
} from "./folder-sidebar";

const entry = (name: string, kind: EntryKind, modifiedMs = 0): FolderEntry => ({
  name,
  relPath: name,
  path: `/root/${name}`,
  kind,
  size: 1,
  modifiedMs,
  createdMs: 0,
  isNew: false,
  subtitle: null,
  opens: kind === "directory",
  closedReason: null,
});

describe("visibleEntries", () => {
  const entries = [
    entry("Season 1", "directory", 5),
    entry("old.mkv", "video", 1),
    entry("new.de.srt", "subtitle", 9),
    entry("pack.zip", "archive", 3),
  ];

  it("hides the kinds switched off but always shows folders", () => {
    expect(visibleEntries(entries, ["subtitle"], "", "name").map((e) => e.name)).toEqual([
      "Season 1",
      "new.de.srt",
    ]);
  });

  it("filters by a part of the name, without case", () => {
    expect(visibleEntries(entries, ["video", "subtitle", "archive"], "MKV", "name").map((e) => e.name)).toEqual([
      "old.mkv",
    ]);
  });

  it("sorts the newest file first and keeps folders on top", () => {
    expect(visibleEntries(entries, ["video", "subtitle", "archive"], "", "newest").map((e) => e.name)).toEqual([
      "Season 1",
      "new.de.srt",
      "pack.zip",
      "old.mkv",
    ]);
  });
});

describe("names and labels", () => {
  it("labels a file by its ending", () => {
    expect(extensionLabel("movie.de.forced.srt")).toBe("SRT");
    expect(extensionLabel("README")).toBe("FILE");
    expect(extensionLabel(".hidden")).toBe("FILE");
    expect(extensionLabel("a.matroska")).toBe("MATR");
  });

  it("keeps the end of a long name whole", () => {
    expect(splitForMiddleTruncation("short.srt")).toEqual({ head: "", tail: "short.srt" });
    expect(splitForMiddleTruncation("A very long movie name.de.forced.srt")).toEqual({
      head: "A very long movie na",
      tail: "me.de.forced.srt",
    });
  });

  it("never ends the head with a space, which the browser would drop", () => {
    // Showed as "EnglishEAC3 Atmos 5.1" in the track table.
    expect(splitForMiddleTruncation("English EAC3 Atmos 5.1", 14)).toEqual({
      head: "English",
      tail: " EAC3 Atmos 5.1",
    });
    expect(splitForMiddleTruncation("Full German   (SRT) forced", 14)).toEqual({
      head: "Full German",
      tail: "   (SRT) forced",
    });
    // A head of spaces only is no head.
    expect(splitForMiddleTruncation("   EAC3 Atmos 5.1", 14)).toEqual({ head: "", tail: "   EAC3 Atmos 5.1" });
  });

  it("formats sizes", () => {
    expect(formatSize(null)).toBe("");
    expect(formatSize(0)).toBe("");
    expect(formatSize(12)).toBe("12 B");
    expect(formatSize(1536)).toBe("1.5 KB");
    expect(formatSize(1.4 * 1024 ** 3)).toBe("1.4 GB");
    expect(formatSize(250 * 1024 ** 2)).toBe("250 MB");
  });

  it("shortens favorite names", () => {
    expect(favoriteInitials("Movies 4K")).toBe("M4");
    expect(favoriteInitials("Incoming")).toBe("IN");
    expect(favoriteInitials("  ")).toBe("?");
  });

  it("clamps the width", () => {
    expect(clampWidth(100)).toBe(220);
    expect(clampWidth(300.4)).toBe(300);
    expect(clampWidth(9999)).toBe(560);
  });
});

describe("paths inside a favorite", () => {
  it("goes up and down with either separator", () => {
    expect(parentPath("Season 1\\Subs")).toBe("Season 1");
    expect(parentPath("Season 1")).toBe("");
    expect(parentPath("")).toBe("");
    expect(childPath("", "Season 1")).toBe("Season 1");
    expect(childPath("Show\\Season 1", "Subs")).toBe("Show/Season 1/Subs");
  });

  it("lists the folders above, from the favorite down to the parent", () => {
    expect(ancestorPaths("Show\\Season 1\\Subs")).toEqual(["", "Show", "Show/Season 1"]);
    expect(ancestorPaths("Show")).toEqual([""]);
    expect(ancestorPaths("")).toEqual([]);
  });

  it("builds the clickable path above", () => {
    expect(breadcrumb("Downloads", "Show\\Season 1")).toEqual([
      { label: "Downloads", relPath: "" },
      { label: "Show", relPath: "Show" },
      { label: "Season 1", relPath: "Show/Season 1" },
    ]);
  });
});

describe("typeAheadIndex", () => {
  const names = ["Alpha", "Star Trek", "Stargate", "star wars", "Zulu"];

  it("jumps to the first name starting with the typed letters", () => {
    expect(typeAheadIndex(names, "sta", 0)).toBe(1);
    expect(typeAheadIndex(names, "stargate", 0)).toBe(2);
    expect(typeAheadIndex(names, "z", 0)).toBe(4);
    expect(typeAheadIndex(names, "q", 0)).toBe(-1);
  });

  it("goes on to the next name with the same letter typed again, and wraps", () => {
    expect(typeAheadIndex(names, "s", 1)).toBe(2);
    expect(typeAheadIndex(names, "ss", 2)).toBe(3);
    expect(typeAheadIndex(names, "s", 3)).toBe(1);
  });

  it("keeps the current row while it still fits the longer text", () => {
    expect(typeAheadIndex(names, "star w", 3)).toBe(3);
  });
});

describe("createRequestGate", () => {
  it("accepts only the answer to the newest request", () => {
    const gate = createRequestGate();
    const slow = gate.next();
    const clicked = gate.next();
    // The slow drive answers last: its answer is dropped.
    expect(gate.isCurrent(clicked)).toBe(true);
    expect(gate.isCurrent(slow)).toBe(false);
  });
});

describe("keepsEditing", () => {
  it("ends editing once the last favorite is removed, so \"Add folder\" shows again", () => {
    expect(keepsEditing(true, 0)).toBe(false);
  });

  it("goes on while favorites are left, and stays off when off", () => {
    expect(keepsEditing(true, 1)).toBe(true);
    expect(keepsEditing(false, 3)).toBe(false);
    expect(keepsEditing(false, 0)).toBe(false);
  });
});

describe("first paint of the sidebar", () => {
  /** A localStorage that lives in memory; `broken` throws like a profile without storage. */
  const useStorage = (values: Record<string, string> = {}, broken = false) => {
    const store = new Map(Object.entries(values));
    vi.stubGlobal("window", {
      localStorage: {
        getItem: (key: string) => {
          if (broken) throw new Error("no storage");
          return store.get(key) ?? null;
        },
        setItem: (key: string, value: string) => {
          if (broken) throw new Error("no storage");
          store.set(key, value);
        },
      },
    });
    return store;
  };

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("starts open and as wide as at the last start, so it does not jump open", () => {
    useStorage();
    cacheLook({ open: true, width: 333 });
    const first = initialSidebar();
    expect(first.open).toBe(true);
    expect(first.width).toBe(333);
    expect(first.sort).toBe("name");
  });

  it("falls back to closed and the default width without a usable value", () => {
    useStorage({ "muxo-folder-sidebar": "not json" });
    expect(cachedLook()).toEqual({ open: false, width: 280 });
    useStorage({ "muxo-folder-sidebar": JSON.stringify({ open: "yes", width: 300 }) });
    expect(cachedLook()).toEqual({ open: false, width: 280 });
    useStorage({}, true);
    expect(cachedLook()).toEqual({ open: false, width: 280 });
    expect(() => cacheLook({ open: true, width: 300 })).not.toThrow();
  });

  it("keeps a remembered width within bounds", () => {
    useStorage({ "muxo-folder-sidebar": JSON.stringify({ open: true, width: 5000 }) });
    expect(cachedLook()).toEqual({ open: true, width: 560 });
  });
});

describe("trashMessage", () => {
  it("says how many moved and where to get them back", () => {
    expect(trashMessage({ trashed: ["a.mkv"], failed: [] })).toEqual({
      text: "Moved to the Recycle Bin. Restore from there if needed.",
      tone: "info",
    });
    expect(trashMessage({ trashed: ["a.mkv", "b.srt"], failed: [] }).text).toMatch(/^2 items moved/);
  });

  it("names each entry that did not move, with its reason, as a warning", () => {
    const message = trashMessage({
      trashed: ["a.mkv"],
      failed: [
        { relPath: "", reason: "The favorite folder itself cannot be removed here" },
        { relPath: "b.srt", reason: "It is no longer there" },
      ],
    });
    expect(message.tone).toBe("warning");
    expect(message.text).toBe(
      "Moved to the Recycle Bin. Restore from there if needed. 2 items not moved: the favorite folder (The favorite folder itself cannot be removed here); b.srt (It is no longer there).",
    );
  });
});
