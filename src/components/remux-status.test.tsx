import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { QuickEdit_Serialize } from "@/bindings";

import { QuickEditButton } from "./remux-status";

const ready: QuickEdit_Serialize = { changed: 2, blocker: null };

/** The button as the details show it, with the spy for the write. */
function renderButton(quickEdit: QuickEdit_Serialize | null = ready, disabled = false) {
  const onConfirm = vi.fn();
  render(<QuickEditButton quickEdit={quickEdit} disabled={disabled} onConfirm={onConfirm} />);
  return { onConfirm, user: userEvent.setup() };
}

describe("QuickEditButton", () => {
  // ta09 B4: Quick-Edit writes into the original file, so a click only asks first.
  it("asks before it writes into the original file", async () => {
    const { onConfirm, user } = renderButton();
    await user.click(screen.getByRole("button", { name: "Edit in place" }));
    expect(onConfirm).not.toHaveBeenCalled();
    expect(screen.getByRole("group", { name: "Write 2 changed tracks into the original file?" })).toBeTruthy();
  });

  it("writes once the question is confirmed", async () => {
    const { onConfirm, user } = renderButton();
    await user.click(screen.getByRole("button", { name: "Edit in place" }));
    await user.click(screen.getByRole("button", { name: "Edit in place" }));
    expect(onConfirm).toHaveBeenCalledTimes(1);
    // Back to the button, no question left.
    expect(screen.queryByRole("group")).toBeNull();
  });

  it("goes back without writing on Cancel", async () => {
    const { onConfirm, user } = renderButton();
    await user.click(screen.getByRole("button", { name: "Edit in place" }));
    await user.click(screen.getByRole("button", { name: "Cancel" }));
    expect(onConfirm).not.toHaveBeenCalled();
    expect(screen.getByRole("button", { name: "Edit in place" })).toBeTruthy();
  });

  it("does not ask when the proposal needs a remux", async () => {
    const { onConfirm, user } = renderButton({ changed: 1, blocker: "removed" });
    const button = screen.getByRole("button", { name: /^Edit in place: not possible\./ });
    await user.click(button);
    expect(onConfirm).not.toHaveBeenCalled();
    expect(screen.queryByRole("group")).toBeNull();
  });

  it("asks for several files by their count", async () => {
    const onConfirm = vi.fn();
    const user = userEvent.setup();
    render(<QuickEditButton quickEdit={null} count={3} disabled={false} onConfirm={onConfirm} />);
    await user.click(screen.getByRole("button", { name: "Edit 3 in place" }));
    expect(screen.getByRole("group", { name: "Write the changes into 3 original files?" })).toBeTruthy();
    expect(onConfirm).not.toHaveBeenCalled();
  });
});
