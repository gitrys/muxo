import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { Command } from "./server-ssh";

describe("Command: a command to run on the server", () => {
  it("shows the command and copies exactly it, named as a command for screen readers", async () => {
    const user = userEvent.setup();
    const text = "sudo systemctl suspend";
    render(<Command text={text} />);
    expect(screen.getByText(text)).toBeTruthy();

    // userEvent.setup() puts its own clipboard on the navigator; watch what reaches it.
    const writeText = vi.spyOn(navigator.clipboard, "writeText");
    await user.click(screen.getByRole("button", { name: "Copy the command" }));
    expect(writeText.mock.lastCall).toEqual([text]);
  });
});
