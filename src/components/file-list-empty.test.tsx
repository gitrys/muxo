import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { FileActions_Serialize } from "@/bindings";
import type { FileMenuActions } from "@/components/file-list-menu";
import type { Work } from "@/lib/work";
import { FileList } from "./file-list";

vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  return {
    ...actual,
    commands: {
      ...actual.commands,
      collapsedGroups: vi.fn(() => Promise.resolve({ status: "ok", data: [] })),
      setCollapsedGroups: vi.fn(() => Promise.resolve({ status: "ok", data: [] })),
    },
  };
});

const work: Work = {
  view: undefined as never,
  of: () => undefined,
  actions: () => ({}) as FileActions_Serialize,
  locked: () => false,
  quickEditable: () => false,
};
const menu = new Proxy({}, { get: () => vi.fn() }) as FileMenuActions;

function renderEmpty(onAddTmdbKey: (() => void) | null) {
  render(
    <FileList
      files={[]}
      onAddTmdbKey={onAddTmdbKey}
      current={null}
      selection={{ ids: new Set(), anchor: null }}
      onChange={vi.fn()}
      onRemove={vi.fn()}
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
    />,
  );
}

describe("FileList empty, first start (G34, D212)", () => {
  it("says what the TMDB key is for and leads to it while none is saved", async () => {
    const add = vi.fn();
    renderEmpty(add);
    await userEvent.setup().click(screen.getByRole("button", { name: "Add a TMDB key" }));
    expect(add).toHaveBeenCalled();
  });

  it("says nothing of it with a key", () => {
    renderEmpty(null);
    expect(screen.queryByRole("button", { name: "Add a TMDB key" })).toBeNull();
  });
});
