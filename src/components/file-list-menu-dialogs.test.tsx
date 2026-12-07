import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { LibraryFile_Serialize } from "@/bindings";
import { QuickEditDialog, RemoveFilesDialog } from "./file-list-menu";

// The dialogs show only path and name.
const file = (name: string) => ({ path: `D:\${name}`, name }) as unknown as LibraryFile_Serialize;
const three = [file("A.mkv"), file("B.mkv"), file("C.mkv")];

describe("QuickEditDialog (D28)", () => {
  it("names the count and writes only on its button", async () => {
    const user = userEvent.setup();
    const onConfirm = vi.fn();
    const onCancel = vi.fn();
    render(<QuickEditDialog files={three} onConfirm={onConfirm} onCancel={onCancel} />);

    expect(screen.getByRole("dialog", { name: "Edit 3 files in place?" })).toBeTruthy();
    await user.keyboard("{Escape}");
    expect(onCancel).toHaveBeenCalledTimes(1);
    await user.click(screen.getByRole("button", { name: "Cancel" }));
    expect(onCancel).toHaveBeenCalledTimes(2);
    expect(onConfirm).not.toHaveBeenCalled();

    await user.click(screen.getByRole("button", { name: "Write to 3 files" }));
    expect(onConfirm).toHaveBeenCalledTimes(1);
  });
});

describe("RemoveFilesDialog (D118)", () => {
  it("asks for one file by its name", () => {
    render(<RemoveFilesDialog files={[file("A.mkv")]} onConfirm={vi.fn()} onCancel={vi.fn()} />);
    expect(screen.getByRole("dialog", { name: "Remove A.mkv from the list?" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Remove" })).toBeTruthy();
  });

  it("lists several files and removes nothing on Escape or Cancel", async () => {
    const user = userEvent.setup();
    const onConfirm = vi.fn();
    const onCancel = vi.fn();
    render(<RemoveFilesDialog files={three} onConfirm={onConfirm} onCancel={onCancel} />);

    const dialog = screen.getByRole("dialog", { name: "Remove 3 files from the list?" });
    for (const name of ["A.mkv", "B.mkv", "C.mkv"]) expect(dialog.textContent).toContain(name);
    await user.keyboard("{Escape}");
    await user.click(screen.getByRole("button", { name: "Cancel" }));
    expect(onCancel).toHaveBeenCalledTimes(2);
    expect(onConfirm).not.toHaveBeenCalled();

    await user.click(screen.getByRole("button", { name: "Remove 3" }));
    expect(onConfirm).toHaveBeenCalledTimes(1);
  });
});
