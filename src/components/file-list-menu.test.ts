import { describe, expect, it, vi } from "vitest";
import type { FileActions_Serialize, LibraryFile_Serialize } from "@/bindings";
import type { MenuEntry } from "@/components/ui/menu-entries";
import type { Work } from "@/lib/work";
import { fileMenuEntries, type FileMenuActions } from "./file-list-menu";

function file(path: string, tmdbUncertain = false): LibraryFile_Serialize {
  return { path, name: path.slice(1), facts: { tmdbUncertain } } as unknown as LibraryFile_Serialize;
}

const ALL: FileActions_Serialize = {
  remux: true,
  reanalyse: true,
  revert: true,
  addSubtitle: true,
  reveal: true,
  quickEdit: null,
} as unknown as FileActions_Serialize;

/** Every file allows everything but `off` lists what each file does not allow. */
function work(off: Record<string, Partial<FileActions_Serialize>> = {}, quickEditable = true): Work {
  return {
    view: undefined as never,
    of: () => undefined,
    actions: (path) => ({ ...ALL, ...off[path] }),
    locked: () => false,
    quickEditable: () => quickEditable,
  };
}

const actions: FileMenuActions = {
  remux: vi.fn(),
  quickEdit: vi.fn(),
  reanalyze: vi.fn(),
  revert: vi.fn(),
  remove: vi.fn(),
  originalLanguage: vi.fn(),
  confirmTmdb: vi.fn(),
  reveal: vi.fn(),
  addSubtitle: vi.fn(),
  searchOnline: vi.fn(),
  addSubtitlesToSeason: vi.fn(),
  searchSeasonOnline: vi.fn(),
};

type Item = Extract<MenuEntry, { kind: "item" }>;
const items = (entries: MenuEntry[]) => entries.filter((e): e is Item => e.kind === "item");
const labels = (entries: MenuEntry[]) => entries.map((e) => (e.kind === "item" ? e.label : "—"));
const off = (entries: MenuEntry[]) => items(entries).filter((e) => e.disabled === true || (e.blocked ?? null) !== null).map((e) => e.key);

describe("the file menu as data (UI audit P10)", () => {
  it("offers the entries for one file first, then those for all, in the old order", () => {
    const entries = fileMenuEntries({ files: [file("/a.mkv")], work: work(), actions, asks: false });
    expect(labels(entries)).toEqual([
      "Add subtitle…",
      "Search subtitles online",
      "Show in folder",
      "—",
      "Original language…",
      "Revert all changes",
      "—",
      "Remux",
      "Edit in place",
      "Re-analyse",
      "—",
      "Remove from list",
    ]);
    expect(off(entries)).toEqual([]);
    expect(items(entries).find((e) => e.key === "remove")?.destructive).toBe(true);
  });

  it("offers to confirm the uncertain TMDB matches only, and only when there is one (D185)", () => {
    const sure = fileMenuEntries({ files: [file("/a.mkv"), file("/b.mkv")], work: work(), actions, asks: false });
    expect(items(sure).some((e) => e.key === "confirm-tmdb")).toBe(false);

    const files = [file("/a.mkv", true), file("/b.mkv"), file("/c.mkv", true)];
    const entries = fileMenuEntries({ files, work: work(), actions, asks: false });
    expect(labels(entries).slice(0, 3)).toEqual(["Original language… (3)", "Confirm TMDB match (2)", "Revert all changes (3)"]);
    items(entries).find((e) => e.key === "confirm-tmdb")?.onSelect();
    expect(actions.confirmTmdb).toHaveBeenCalledWith(["/a.mkv", "/c.mkv"]);
  });

  it("puts the season and tree entries of a heading first, without the one-file entries", () => {
    const tree = { canExpand: false, canCollapse: true, expand: vi.fn(), collapse: vi.fn() };
    const entries = fileMenuEntries({
      files: [file("/e1.mkv"), file("/e2.mkv")],
      work: work(),
      actions,
      asks: true,
      season: "season:dark:1",
      tree,
    });
    expect(labels(entries).slice(0, 6)).toEqual([
      "Expand all",
      "Collapse all",
      "—",
      "Add subtitles to episodes…",
      "Search subtitles online for this season",
      "—",
    ]);
    expect(labels(entries)).not.toContain("Show in folder");
    expect(off(entries)).toEqual(["expand"]);
    items(entries).find((e) => e.key === "season-online")?.onSelect();
    expect(actions.searchSeasonOnline).toHaveBeenCalledWith("season:dark:1");
    expect(labels(entries)[entries.length - 1]).toBe("Remove from list… (2)");
  });

  it("counts the files each entry acts on and is off when none can", () => {
    const files = [file("/a.mkv"), file("/b.mkv"), file("/c.mkv")];
    const entries = fileMenuEntries({
      files,
      work: work({ "/a.mkv": { revert: false }, "/b.mkv": { remux: false, revert: false }, "/c.mkv": { revert: false } }),
      actions,
      asks: false,
    });
    expect(labels(entries)).toContain("Remux (2)");
    expect(labels(entries)).toContain("Original language… (3)");
    const revert = items(entries).find((e) => e.key === "revert");
    expect(revert?.label).toBe("Revert all changes");
    expect(revert?.disabled).toBe(true);
    items(entries).find((e) => e.key === "remux")?.onSelect();
    expect(actions.remux).toHaveBeenCalledWith(["/a.mkv", "/c.mkv"]);
  });

  it("blocks Edit in place with the reason when no file can be written", () => {
    const entries = fileMenuEntries({ files: [file("/a.mkv"), file("/b.mkv")], work: work({}, false), actions, asks: false });
    const quick = items(entries).find((e) => e.key === "quick-edit");
    expect(quick?.blocked).toBe("None of these files can be edited in place.");
    expect(quick?.label).toBe("Edit in place");
  });
});
