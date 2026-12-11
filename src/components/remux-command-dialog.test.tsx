import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { commands, type RemuxCommand } from "@/bindings";
import { RemuxCommandDialog } from "./remux-command-dialog";

vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  return { ...actual, commands: { ...actual.commands, remuxCommand: vi.fn() } };
});

// The backend quotes for PowerShell (D90 addendum): the call operator first, names in single quotes.
const command: RemuxCommand = {
  program: "C:\\Program Files\\MKVToolNix\\mkvmerge.exe",
  args: [],
  line:
    "& 'C:\\Program Files\\MKVToolNix\\mkvmerge.exe' -o 'D:\\out\\Film (2).mkv' " +
    "--track-name '1:Commentary \"Director\"' --track-name '2:Film $(Start-Process calc)' 'D:\\in\\Film.mkv'",
  output: "D:\\out\\Film (2).mkv",
};

const remuxCommand = vi.mocked(commands.remuxCommand);

beforeEach(() => {
  remuxCommand.mockReset();
  remuxCommand.mockResolvedValue({ status: "ok", data: command });
});

function renderDialog() {
  const onClose = vi.fn();
  const user = userEvent.setup();
  render(<RemuxCommandDialog path="D:\in\Film.mkv" name="Film.mkv" onClose={onClose} />);
  return { onClose, user };
}

describe("RemuxCommandDialog (D90)", () => {
  it("asks the backend for the command of this file and says nothing is run", async () => {
    renderDialog();
    const dialog = screen.getByRole("dialog", { name: "mkvmerge command" });
    expect(within(dialog).getByText(/Nothing is run or written\./).textContent).toContain("Film.mkv");
    expect(remuxCommand.mock.lastCall).toEqual(["D:\\in\\Film.mkv"]);
    // The line is shown unchanged once it is there, in the labelled block.
    const line = await within(dialog).findByText(command.line);
    expect(line.tagName).toBe("PRE");
    expect(line.getAttribute("aria-label")).toBe("mkvmerge command");
  });

  it("names the file it would write, a free name next to an existing one", async () => {
    renderDialog();
    await screen.findByText(command.line);
    expect(screen.getByText("D:\\out\\Film (2).mkv")).toBeTruthy();
  });

  // D90 addendum: the line is for PowerShell; cmd.exe and Windows PowerShell 5.1 are warned about.
  it("shows the PowerShell line as the backend quoted it and names cmd.exe and PowerShell 7", async () => {
    renderDialog();
    const line = await screen.findByText(command.line);
    expect(line.textContent?.startsWith("& ")).toBe(true);
    expect(line.textContent).toContain("'1:Commentary \"Director\"'");
    expect(line.textContent).toContain("'2:Film $(Start-Process calc)'");
    const hint = screen.getByText(/does not work in cmd\.exe/);
    expect(hint.textContent).toContain("needs PowerShell 7");
  });

  it("offers Copy only once the command is there", async () => {
    let answer: (value: Awaited<ReturnType<typeof commands.remuxCommand>>) => void = () => undefined;
    remuxCommand.mockReturnValueOnce(new Promise((resolve) => (answer = resolve)));
    renderDialog();
    expect(screen.getByRole("status").textContent).toBe("Making the command…");
    expect(screen.queryByRole("button", { name: /Copy/ })).toBeNull();
    answer({ status: "ok", data: command });
    expect(await screen.findByRole("button", { name: "Copy the command" })).toBeTruthy();
  });

  it("copies exactly the shown line", async () => {
    const { user } = renderDialog();
    // userEvent.setup() puts its own clipboard on the navigator; watch what reaches it.
    const writeText = vi.spyOn(navigator.clipboard, "writeText");
    await user.click(await screen.findByRole("button", { name: "Copy the command" }));
    expect(writeText).toHaveBeenCalledTimes(1);
    expect(writeText.mock.lastCall).toEqual([command.line]);
    expect(await screen.findByText("Copied")).toBeTruthy();
  });

  it("closes on Close, on the corner's Close and on Escape", async () => {
    const { onClose, user } = renderDialog();
    await screen.findByText(command.line);
    // The footer's "Close" and the dialog's own one in the corner.
    const buttons = screen.getAllByRole("button", { name: "Close" });
    expect(buttons).toHaveLength(2);
    const footer = buttons.find((b) => b.querySelector(".sr-only") === null);
    const corner = buttons.find((b) => b !== footer);
    if (corner === undefined || footer === undefined) throw new Error("two Close buttons expected");
    await user.click(footer);
    expect(onClose).toHaveBeenCalledTimes(1);
    await user.click(corner);
    expect(onClose).toHaveBeenCalledTimes(2);
    await user.keyboard("{Escape}");
    expect(onClose).toHaveBeenCalledTimes(3);
  });

  it("names the backend's reason when no command can be made, with nothing to copy", async () => {
    const reason = "The added subtitle Film.en.srt is gone: add it again or remove it.";
    remuxCommand.mockResolvedValueOnce({ status: "error", error: { kind: "internal", message: reason } });
    renderDialog();
    expect((await screen.findByRole("alert")).textContent).toBe(reason);
    expect(screen.queryByRole("button", { name: /Copy/ })).toBeNull();
    expect(screen.queryByText(/does not work in cmd\.exe/)).toBeNull();
  });

  it("says when the backend cannot be reached", async () => {
    remuxCommand.mockRejectedValueOnce(new Error("IPC down"));
    renderDialog();
    expect((await screen.findByRole("alert")).textContent).toBe(
      "The mkvmerge command could not be made: Error: IPC down",
    );
  });
});

describe("RemuxCommandDialog: “\"” in a name (H3, D212)", () => {
  it("warns before pasting in Windows PowerShell 5.1, and only then", async () => {
    renderDialog();
    await screen.findByText(command.line);
    expect(screen.getByRole("alert").textContent).toContain("PowerShell 5.1");
  });

  it("has no warning without “\"”", async () => {
    remuxCommand.mockResolvedValue({ status: "ok", data: { ...command, line: "& mkvmerge -o 'D:\\out\\a.mkv' 'D:\\in\\a.mkv'" } });
    renderDialog();
    await screen.findByText(/mkvmerge -o/);
    expect(screen.queryByRole("alert")).toBeNull();
  });
});
