import { useRef, useState } from "react";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { Favorite } from "@/bindings";
import type { FolderSidebarState } from "@/hooks/use-folder-sidebar";
import { initialSidebar } from "@/lib/folder-sidebar";
import { FolderSidebar, type SidebarTargets } from "./folder-sidebar";

const favorite = (id: number, label: string): Favorite => ({ id, label, path: `D:\\${label}`, lastRelPath: "" });

const targets: SidebarTargets = {
  files: [],
  openFile: null,
  addToList: vi.fn(),
  addSubtitles: vi.fn(),
  status: { videos: new Map(), subtitles: new Map() },
};

/** The sidebar with its favorites kept as the hook keeps them; no folder is open. */
function Sidebar({ start }: { start: Favorite[] }) {
  const [favorites, setFavorites] = useState(start);
  const nextId = useRef(100);
  const state: FolderSidebarState = {
    ready: true,
    favorites,
    sidebar: initialSidebar(),
    place: null,
    activeFavorite: null,
    listing: null,
    loading: false,
    listError: null,
    unreachable: new Set(),
    error: null,
    dismissError: vi.fn(),
    filter: "",
    setFilter: vi.fn(),
    selectFavorite: vi.fn(),
    setOpen: vi.fn(),
    openOn: vi.fn(),
    openEntry: vi.fn(),
    navigateTo: vi.fn(),
    goUp: vi.fn(),
    goBack: vi.fn(),
    goForward: vi.fn(),
    refresh: vi.fn(),
    addFavorite: () => {
      const id = nextId.current++;
      setFavorites((shown) => [...shown, favorite(id, "Subtitles")]);
      return Promise.resolve();
    },
    renameFavorite: vi.fn(),
    moveFavorite: vi.fn(),
    removeFavorite: (id: number) => {
      setFavorites((shown) => shown.filter((f) => f.id !== id));
      return Promise.resolve();
    },
    toggleKind: vi.fn(),
    showAllKinds: vi.fn(),
    toggleSort: vi.fn(),
    commitWidth: vi.fn(),
    revealEntry: vi.fn(),
    trash: vi.fn(),
    openInFileManager: vi.fn(),
  };
  return <FolderSidebar state={state} targets={targets} />;
}

describe("FolderSidebar: editing the favorites", () => {
  // 44a710e: editing stayed on after the last favorite went, which hid both ways to add one.
  it("ends once the last favorite is removed, so a new one can be added", async () => {
    const user = userEvent.setup();
    render(<Sidebar start={[favorite(1, "Downloads")]} />);

    await user.click(screen.getByRole("button", { name: "Edit favorites" }));
    await user.click(screen.getByRole("button", { name: "Remove favorite Downloads" }));
    expect(screen.getByText("No favorite folders yet")).toBeTruthy();
    expect(screen.queryByRole("button", { name: /editing favorites|Edit favorites/ })).toBeNull();

    await user.click(screen.getByRole("button", { name: "Add folder" }));
    const edit = screen.getByRole("button", { name: "Edit favorites" });
    expect(edit.getAttribute("aria-pressed")).toBe("false");
    expect(screen.queryByRole("button", { name: "Remove favorite Subtitles" })).toBeNull();
  });

  it("stays on while favorites are left, until Done", async () => {
    const user = userEvent.setup();
    render(<Sidebar start={[favorite(1, "Downloads"), favorite(2, "Films")]} />);

    await user.click(screen.getByRole("button", { name: "Edit favorites" }));
    await user.click(screen.getByRole("button", { name: "Remove favorite Downloads" }));
    const done = screen.getByRole("button", { name: "Done editing favorites" });
    expect(done.getAttribute("aria-pressed")).toBe("true");
    expect(screen.getByRole("button", { name: "Remove favorite Films" })).toBeTruthy();

    await user.click(done);
    expect(screen.getByRole("button", { name: "Edit favorites" }).getAttribute("aria-pressed")).toBe("false");
  });
});
