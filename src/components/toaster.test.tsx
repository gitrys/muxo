import { act, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { currentToasts, dismissToast, INFO_MS, showToast } from "@/lib/toasts";
import { Toaster } from "./toaster";

describe("Toaster (ta02 F5)", () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => {
    act(() => {
      for (const toast of currentToasts()) dismissToast(toast.id);
    });
    vi.useRealTimers();
  });

  it("keeps an info while the mouse is over it", () => {
    render(<Toaster />);
    act(() => void showToast("Added 3 files."));
    const toast = screen.getByRole("status");
    fireEvent.mouseEnter(toast);
    act(() => vi.advanceTimersByTime(INFO_MS + 1000));
    expect(screen.queryByText("Added 3 files.")).not.toBeNull();
    fireEvent.mouseLeave(toast);
    act(() => vi.advanceTimersByTime(INFO_MS));
    expect(screen.queryByText("Added 3 files.")).toBeNull();
  });

  it("keeps an info while the focus is on its button", () => {
    render(<Toaster />);
    act(() => void showToast("Remuxed 2 files.", "info", { label: "Open folder", run: () => {} }));
    const button = screen.getByRole("button", { name: "Open folder" });
    act(() => button.focus());
    act(() => vi.advanceTimersByTime(INFO_MS * 5));
    expect(screen.queryByText("Remuxed 2 files.")).not.toBeNull();
    act(() => button.blur());
    act(() => vi.advanceTimersByTime(INFO_MS * 5));
    expect(screen.queryByText("Remuxed 2 files.")).toBeNull();
  });
});
