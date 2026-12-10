import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { RestoreNotice } from "@/bindings";
import { OPENSUBTITLES_ACCOUNT, PAGE_HEAD, SERVER_LIST, TMDB_KEY } from "@/lib/navigation";
import { RestoreNoticeDialog } from "./restore-notice-dialog";

const notice: RestoreNotice = {
  failed: null,
  gaps: [
    { kind: "tmdbKey" },
    { kind: "openSubtitlesLogin" },
    { kind: "serverLogin", name: "NAS" },
    { kind: "toolFolder", package: "ffmpeg", folder: "D:\\ffmpeg\\bin" },
  ],
};

describe("RestoreNoticeDialog", () => {
  it("lists what to set up again, each with a link to its settings", async () => {
    const onOpen = vi.fn();
    const onClose = vi.fn();
    render(<RestoreNoticeDialog notice={notice} onOpen={onOpen} onClose={onClose} />);
    expect(screen.getByRole("dialog", { name: "Database restored" })).toBeTruthy();
    expect(screen.getByText(/NAS: its SSH key is not in this keyring/)).toBeTruthy();
    expect(screen.getByText(/ffmpeg: the folder D:\\ffmpeg\\bin is not on this PC/)).toBeTruthy();

    await userEvent.click(screen.getByRole("button", { name: "Open TMDB" }));
    expect(onOpen).toHaveBeenLastCalledWith("tmdb", TMDB_KEY);
    await userEvent.click(screen.getByRole("button", { name: "Open OpenSubtitles account" }));
    expect(onOpen).toHaveBeenLastCalledWith("opensubtitles", OPENSUBTITLES_ACCOUNT);
    await userEvent.click(screen.getByRole("button", { name: "Open Servers" }));
    expect(onOpen).toHaveBeenLastCalledWith("servers", SERVER_LIST);
    await userEvent.click(screen.getByRole("button", { name: "Open Tools" }));
    expect(onOpen).toHaveBeenLastCalledWith("tools", PAGE_HEAD);
    expect(onClose).not.toHaveBeenCalled();
  });

  it("closes with Close and with Escape", async () => {
    const onClose = vi.fn();
    render(<RestoreNoticeDialog notice={notice} onOpen={vi.fn()} onClose={onClose} />);
    const buttons = screen.getAllByRole("button", { name: "Close" });
    await userEvent.click(buttons[0]);
    expect(onClose).toHaveBeenCalledTimes(1);
    await userEvent.keyboard("{Escape}");
    expect(onClose).toHaveBeenCalledTimes(2);
  });

  it("says why a restore failed", () => {
    render(
      <RestoreNoticeDialog
        notice={{ failed: "The database could not be opened: file is not a database.", gaps: [] }}
        onOpen={vi.fn()}
        onClose={vi.fn()}
      />,
    );
    expect(screen.getByRole("dialog", { name: "The restore failed" })).toBeTruthy();
    expect(screen.getByRole("alert").textContent).toContain("file is not a database");
  });
});
