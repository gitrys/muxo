import { useRef, useState } from "react";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { Favorite, FavoriteListing_Serialize, FolderEntry_Serialize } from "@/bindings";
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

/** The sidebar with its favorites kept as the hook keeps them; no folder is open unless `open` has one. */
function Sidebar({ start, open }: { start: Favorite[]; open?: Partial<FolderSidebarState> }) {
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
    ...open,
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

const video = (name: string): FolderEntry_Serialize => ({
  name,
  relPath: name,
  path: `D:\\Films\\${name}`,
  kind: "video",
  size: 1,
  modifiedMs: 0,
  createdMs: 0,
  isNew: false,
  subtitle: null,
  opens: false,
  closedReason: null,
});

const films: FavoriteListing_Serialize = {
  favoriteId: 1,
  relPath: "",
  path: "D:\\Films",
  entries: [video("Alien.mkv"), video("Heat.mkv"), video("Ronin.mkv")],
  truncated: false,
  watching: true,
  canTrash: true,
  inArchive: false,
};

describe("FolderSidebar: keys act on the selected rows", () => {
  const setup = async () => {
    // jsdom does not lay out, so it has no scrolling.
    Element.prototype.scrollIntoView = vi.fn();
    const trash = vi.fn(() => Promise.resolve());
    const user = userEvent.setup();
    render(
      <Sidebar
        start={[favorite(1, "Films")]}
        open={{ activeFavorite: favorite(1, "Films"), place: { favoriteId: 1, relPath: "" }, listing: films, trash }}
      />,
    );
    // Alien and Heat selected; Ronin added and taken out again, so the keyboard is still on it.
    await user.click(screen.getByRole("option", { name: /Alien/ }));
    await user.keyboard("{Control>}");
    await user.click(screen.getByRole("option", { name: /Heat/ }));
    await user.click(screen.getByRole("option", { name: /Ronin/ }));
    await user.click(screen.getByRole("option", { name: /Ronin/ }));
    await user.keyboard("{/Control}");
    screen.getByRole("listbox").focus();
    return { trash, user };
  };

  it("Delete leaves the row alone that Ctrl+click just took out of the selection", async () => {
    const { trash, user } = await setup();
    await user.keyboard("{Delete}");
    expect(trash).toHaveBeenCalledTimes(1);
    expect(trash).toHaveBeenCalledWith([video("Alien.mkv"), video("Heat.mkv")]);
  });

  it("Enter adds the selected videos, not the one taken out", async () => {
    const { user } = await setup();
    await user.keyboard("{Enter}");
    expect(targets.addToList).toHaveBeenCalledWith(["D:\\Films\\Alien.mkv", "D:\\Films\\Heat.mkv"]);
  });
});
