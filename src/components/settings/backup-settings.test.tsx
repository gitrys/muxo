import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { open, save } from "@tauri-apps/plugin-dialog";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { commands } from "@/bindings";
import { BackupSettings, backupName, passwordProblem } from "./backup-settings";

vi.mock("@tauri-apps/plugin-dialog", () => ({ open: vi.fn(), save: vi.fn() }));

const { backend } = vi.hoisted(() => ({ backend: { pending: false, refusal: null as string | null } }));

vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  const answer = <T,>(data: T) =>
    Promise.resolve(
      backend.refusal === null
        ? { status: "ok" as const, data }
        : { status: "error" as const, error: { kind: "invalidInput", message: backend.refusal } },
    );
  return {
    ...actual,
    commands: {
      ...actual.commands,
      restorePending: vi.fn(() => Promise.resolve({ status: "ok" as const, data: backend.pending })),
      backUpDatabase: vi.fn(() => answer(null)),
      restoreDatabase: vi.fn(() => answer(null)),
      cancelRestore: vi.fn(() => answer(null)),
    },
  };
});

beforeEach(() => {
  backend.pending = false;
  backend.refusal = null;
  vi.clearAllMocks();
});

describe("BackupSettings", () => {
  it("offers a dated name and saves the backup where it was chosen", async () => {
    expect(backupName(new Date(2026, 11, 5))).toBe("muxo-backup-2026-12-05.db");
    vi.mocked(save).mockResolvedValue("C:\\Backups\\muxo.db");
    render(<BackupSettings />);
    await userEvent.click(await screen.findByRole("button", { name: "Save backup…" }));
    expect(commands.backUpDatabase).toHaveBeenCalledWith("C:\\Backups\\muxo.db", null);
    expect(await screen.findByText("Saved as C:\\Backups\\muxo.db")).toBeTruthy();
  });

  it("asks before a restore, and Cancel restores nothing", async () => {
    vi.mocked(open).mockResolvedValue("/home/me/muxo-backup.db");
    render(<BackupSettings />);
    await userEvent.click(await screen.findByRole("button", { name: "Restore from backup…" }));
    const question = await screen.findByRole("group", { name: "Restore from this backup?" });
    expect(question.textContent).toContain("muxo-backup.db");
    await userEvent.click(screen.getByRole("button", { name: "Cancel" }));
    expect(commands.restoreDatabase).not.toHaveBeenCalled();
    expect(screen.getByRole("button", { name: "Restore from backup…" })).toBeTruthy();
  });

  it("after Restore says the restore waits for the next start, and can cancel it", async () => {
    vi.mocked(open).mockResolvedValue("/home/me/muxo-backup.db");
    render(<BackupSettings />);
    await userEvent.click(await screen.findByRole("button", { name: "Restore from backup…" }));
    await userEvent.click(await screen.findByRole("button", { name: "Restore" }));
    expect(commands.restoreDatabase).toHaveBeenCalledWith("/home/me/muxo-backup.db");
    expect(await screen.findByText("The restore waits: close Muxo and start it again.")).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: "Cancel restore" }));
    expect(commands.cancelRestore).toHaveBeenCalled();
    expect(await screen.findByRole("button", { name: "Restore from backup…" })).toBeTruthy();
  });

  it("shows why a backup was refused", async () => {
    vi.mocked(open).mockResolvedValue("/home/me/notes.db");
    backend.refusal = "/home/me/notes.db is no backup of Muxo's database.";
    render(<BackupSettings />);
    await userEvent.click(await screen.findByRole("button", { name: "Restore from backup…" }));
    await userEvent.click(await screen.findByRole("button", { name: "Restore" }));
    expect((await screen.findByRole("alert")).textContent).toContain("is no backup of Muxo's database.");
    expect(screen.queryByText("The restore waits: close Muxo and start it again.")).toBeNull();
  });

  it("includes the keys only with a long enough password typed twice", async () => {
    expect(passwordProblem("eleven char", "eleven char")).toContain("at least 12");
    expect(passwordProblem("long enough!", "long enougj!")).toBe("The two passwords differ.");
    expect(passwordProblem("long enough!", "long enough!")).toBeNull();
    vi.mocked(save).mockResolvedValue("/backups/muxo.db");
    render(<BackupSettings />);
    await userEvent.click(await screen.findByRole("switch", { name: "Include keys and logins" }));
    const saveButton = screen.getByRole("button", { name: "Save backup…" }) as HTMLButtonElement;
    await userEvent.type(screen.getByLabelText("Password for the keys"), "correct horse");
    // A rough strength shows while typing (D214).
    expect(screen.getByText(/Strength:/).textContent).toMatch(/bits/);
    await userEvent.type(screen.getByLabelText("Repeat the password"), "correct hors");
    expect(screen.getByText("The two passwords differ.")).toBeTruthy();
    expect(saveButton.disabled).toBe(true);
    await userEvent.type(screen.getByLabelText("Repeat the password"), "e");
    expect(saveButton.disabled).toBe(false);
    await userEvent.click(saveButton);
    expect(commands.backUpDatabase).toHaveBeenCalledWith("/backups/muxo.db", "correct horse");
    // The password is not kept on the page.
    expect((screen.getByLabelText("Password for the keys") as HTMLInputElement).value).toBe("");
  });
});
