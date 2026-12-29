import { act, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { describe, expect, it, vi } from "vitest";
import type { FileActions_Serialize, LibraryFile_Serialize } from "@/bindings";
import type { FileMenuActions } from "@/components/file-list-menu";
import type { MultiSelection } from "@/lib/selection";
import type { Work } from "@/lib/work";
import { FileList } from "./file-list";

vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  return {
    ...actual,
    commands: {
      ...actual.commands,
      collapsedGroups: vi.fn(() => Promise.resolve({ status: "ok", data: [] })),
      setCollapsedGroups: vi.fn(() =>
        Promise.resolve({ status: "ok", data: [] }),
      ),
    },
  };
});

const movie = (name: string) =>
  ({
    path: `D:\\${name}`,
    name,
    size: null,
    status: { status: "pending" },
    series: null,
    facts: { needsReview: false, tmdbUncertain: false },
  }) as unknown as LibraryFile_Serialize;

const FILES = [movie("Alien.mkv"), movie("Heat.mkv"), movie("Ronin.mkv")];

const work: Work = {
  view: undefined as never,
  of: () => undefined,
  actions: () => ({}) as FileActions_Serialize,
  locked: () => false,
  quickEditable: () => false,
};

const menu = new Proxy({}, { get: () => vi.fn() }) as FileMenuActions;

/** The list as the app holds it: removing takes the files out (the backend's answer arrives later). */
function Harness({
  onRemoved,
  onPaths,
}: {
  onRemoved: (remove: () => void) => void;
  onPaths?: (paths: string[]) => void;
}) {
  const [files, setFiles] = useState(FILES);
  const [current, setCurrent] = useState<string | null>(null);
  const [selection, setSelection] = useState<MultiSelection>({
    ids: new Set(),
    anchor: null,
  });
  return (
    <>
      <button
        type="button"
        onClick={() =>
          setFiles((prev) => prev.filter((f) => f.path !== current))
        }
      >
        Remove current elsewhere
      </button>
      <FileList
        files={files}
        current={current}
        selection={selection}
        onChange={(path, next) => {
          setCurrent(path);
          setSelection(next);
        }}
        onRemove={(paths) => {
          onPaths?.(paths);
          onRemoved(() =>
            setFiles((prev) => prev.filter((f) => !paths.includes(f.path))),
          );
        }}
        confirmRemoval={false}
        analysing={false}
        work={work}
        showDone
        onToggleShowDone={vi.fn()}
        onClearDone={vi.fn()}
        filter="all"
        onFilter={vi.fn()}
        onAddFiles={vi.fn()}
        onAddFolder={vi.fn()}
        onDrop={vi.fn()}
        menu={menu}
        selectedGroup={null}
        onSelectGroup={vi.fn()}
      />
    </>
  );
}

const row = (name: string) =>
  screen.getByRole("button", { name: new RegExp(`^${name}`) });

describe("FileList: Delete keeps keyboard focus in the list (ta04 A3)", () => {
  it("moves focus and selection to the row that takes the removed one's place", async () => {
    let finish = () => {};
    render(<Harness onRemoved={(remove) => (finish = remove)} />);
    await screen.findByRole("button", { name: /^Alien/ });
    await userEvent.click(row("Heat.mkv"));
    await userEvent.keyboard("{Delete}");
    // The row is still shown until the backend answers.
    expect(row("Heat.mkv")).toBeTruthy();
    act(() => finish());
    await waitFor(() => expect(document.activeElement).toBe(row("Ronin.mkv")));
    expect(row("Ronin.mkv").getAttribute("aria-current")).toBe("true");
  });

  it("takes the previous row when the last one is removed", async () => {
    let finish = () => {};
    render(<Harness onRemoved={(remove) => (finish = remove)} />);
    await screen.findByRole("button", { name: /^Alien/ });
    await userEvent.click(row("Ronin.mkv"));
    await userEvent.keyboard("{Delete}");
    act(() => finish());
    await waitFor(() => expect(document.activeElement).toBe(row("Heat.mkv")));
  });

  it("leaves the focus alone when the removal started outside the list", async () => {
    render(<Harness onRemoved={() => {}} />);
    await screen.findByRole("button", { name: /^Alien/ });
    await userEvent.click(row("Heat.mkv"));
    const outside = screen.getByRole("button", {
      name: "Remove current elsewhere",
    });
    await userEvent.click(outside);
    await waitFor(() =>
      expect(screen.queryByRole("button", { name: /^Heat/ })).toBeNull(),
    );
    expect(document.activeElement).toBe(outside);
  });
});

describe("FileList: Delete acts on the selected rows", () => {
  it("leaves the row alone that Ctrl+click just took out of the selection", async () => {
    const onPaths = vi.fn();
    render(<Harness onRemoved={() => {}} onPaths={onPaths} />);
    await screen.findByRole("button", { name: /^Alien/ });
    const user = userEvent.setup();
    await user.click(row("Alien.mkv"));
    await user.keyboard("{Control>}");
    await user.click(row("Heat.mkv"));
    await user.click(row("Ronin.mkv"));
    await user.click(row("Ronin.mkv"));
    await user.keyboard("{/Control}{Delete}");
    expect(onPaths.mock.calls).toEqual([[["D:\\Alien.mkv", "D:\\Heat.mkv"]]]);
  });
});
