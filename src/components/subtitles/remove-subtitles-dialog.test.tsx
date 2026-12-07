import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { type RemovedSubtitle, RemoveSubtitlesDialog } from "./remove-subtitles-dialog";

const two: RemovedSubtitle[] = [
  { key: "a", fileName: "Movie.en.srt", videoName: "Movie.mkv" },
  { key: "b", fileName: "Movie.de.srt", videoName: "Movie.mkv" },
];

/** The dialog for two subtitles, with the spies for both ways out. */
function renderDialog(restore = false) {
  const onConfirm = vi.fn();
  const onClose = vi.fn();
  render(<RemoveSubtitlesDialog subtitles={two} restore={restore} onConfirm={onConfirm} onClose={onClose} />);
  return { onConfirm, onClose, user: userEvent.setup() };
}

describe("RemoveSubtitlesDialog", () => {
  it("closes on Escape without removing anything", async () => {
    const { onConfirm, onClose, user } = renderDialog();
    expect(screen.getByRole("dialog")).toBeTruthy();
    await user.keyboard("{Escape}");
    expect(onClose).toHaveBeenCalledTimes(1);
    expect(onConfirm).not.toHaveBeenCalled();
  });

  it("closes on Cancel without removing anything", async () => {
    const { onConfirm, onClose, user } = renderDialog();
    await user.click(screen.getByRole("button", { name: "Cancel" }));
    expect(onClose).toHaveBeenCalledTimes(1);
    expect(onConfirm).not.toHaveBeenCalled();
  });

  it("names the count on its button", () => {
    renderDialog();
    expect(screen.getByRole("button", { name: "Remove 2" })).toBeTruthy();
  });

  it("asks to restore with its own button", () => {
    renderDialog(true);
    expect(screen.getByRole("button", { name: "Restore 2" })).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Remove 2" })).toBeNull();
  });

  it("removes and closes on its button", async () => {
    const { onConfirm, onClose, user } = renderDialog();
    await user.click(screen.getByRole("button", { name: "Remove 2" }));
    expect(onConfirm).toHaveBeenCalledTimes(1);
    expect(onClose).toHaveBeenCalledTimes(1);
  });
});
