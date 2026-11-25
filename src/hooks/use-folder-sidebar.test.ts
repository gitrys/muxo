import { describe, expect, it, vi } from "vitest";

// The hook module imports the Tauri bindings and the dialog; samePlace needs none of them.
// The constants stay real (the sidebar's widths and kinds come from them, D87); no commands run.
vi.mock("@/bindings", async (importOriginal) => ({
  ...(await importOriginal<typeof import("@/bindings")>()),
  commands: {},
  events: {},
}));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: vi.fn() }));

const { samePlace } = await import("./use-folder-sidebar");

describe("samePlace", () => {
  it("takes a change of the folder shown (D57)", () => {
    expect(samePlace({ favoriteId: 1, relPath: "Season 1" }, { favoriteId: 1, relPath: "Season 1" })).toBe(true);
  });

  it("ignores a change of a folder left meanwhile or of another favorite", () => {
    expect(samePlace({ favoriteId: 1, relPath: "Season 1" }, { favoriteId: 1, relPath: "" })).toBe(false);
    expect(samePlace({ favoriteId: 2, relPath: "Season 1" }, { favoriteId: 1, relPath: "Season 1" })).toBe(false);
    expect(samePlace({ favoriteId: 1, relPath: "" }, null)).toBe(false);
  });
});
