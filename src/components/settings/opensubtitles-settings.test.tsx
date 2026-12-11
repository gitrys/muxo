import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { commands } from "@/bindings";
import { OpenSubtitlesSettings } from "./opensubtitles-settings";

vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  return {
    ...actual,
    commands: {
      ...actual.commands,
      opensubtitlesStatus: vi.fn(),
      setOpensubtitlesKey: vi.fn(),
      removeOpensubtitlesKey: vi.fn(),
      onlineSubtitlesSettings: vi.fn(),
      setOnlineSubtitlesSettings: vi.fn(),
      opensubtitlesLoginStatus: vi.fn(),
      setOpensubtitlesLogin: vi.fn(),
      removeOpensubtitlesLogin: vi.fn(),
    },
  };
});

const ok = <T,>(data: T) => ({ status: "ok" as const, data });

describe("OpenSubtitlesSettings (D187)", () => {
  beforeEach(() => {
    vi.mocked(commands.opensubtitlesStatus).mockResolvedValue(ok({ state: "none", note: null }));
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ sources: ["subdl"], sendMoviehash: true }));
    vi.mocked(commands.opensubtitlesLoginStatus).mockResolvedValue(ok({ state: "none", username: null, note: null }));
    vi.mocked(commands.setOnlineSubtitlesSettings).mockImplementation((value) =>
      Promise.resolve(ok({ sources: value.sources ?? ["subdl"], sendMoviehash: value.sendMoviehash ?? true })),
    );
  });

  it("saves a key and shows where it is kept", async () => {
    const user = userEvent.setup();
    vi.mocked(commands.setOpensubtitlesKey).mockResolvedValue(ok({ state: "saved", note: null }));
    render(<OpenSubtitlesSettings />);
    expect(await screen.findByText(/No key: the Online subtitles tab cannot search OpenSubtitles/)).toBeTruthy();

    await user.type(screen.getByLabelText("OpenSubtitles API key"), "abc123");
    await user.click(screen.getByRole("button", { name: "Save" }));

    expect(commands.setOpensubtitlesKey).toHaveBeenCalledWith("abc123");
    expect(await screen.findByText("Saved in the system keyring.")).toBeTruthy();
    expect((screen.getByLabelText("OpenSubtitles API key") as HTMLInputElement).value).toBe("");
  });

  it("shows why a key was refused", async () => {
    const user = userEvent.setup();
    vi.mocked(commands.setOpensubtitlesKey).mockResolvedValue({
      status: "error",
      error: { kind: "invalidInput", message: "OpenSubtitles does not accept this key." },
    } as Awaited<ReturnType<typeof commands.setOpensubtitlesKey>>);
    render(<OpenSubtitlesSettings />);
    await user.type(await screen.findByLabelText("OpenSubtitles API key"), "bad");
    await user.click(screen.getByRole("button", { name: "Save" }));
    expect((await screen.findByRole("alert")).textContent).toContain("does not accept this key");
  });

  it("switches the hash off and keeps the service", async () => {
    const user = userEvent.setup();
    render(<OpenSubtitlesSettings />);
    const hash = await screen.findByRole("switch", { name: "Send the video’s hash" });
    expect(hash.getAttribute("aria-checked")).toBe("true");
    await user.click(hash);
    expect(commands.setOnlineSubtitlesSettings).toHaveBeenCalledWith({ sources: ["subdl"], sendMoviehash: false });
    await waitFor(() => expect(hash.getAttribute("aria-checked")).toBe("false"));
  });

  it("logs in with an account only once there is a key, and logs out", async () => {
    const user = userEvent.setup();
    vi.mocked(commands.opensubtitlesStatus).mockResolvedValue(ok({ state: "saved", note: null }));
    vi.mocked(commands.setOpensubtitlesLogin).mockResolvedValue(ok({ state: "saved", username: "me", note: null }));
    vi.mocked(commands.removeOpensubtitlesLogin).mockResolvedValue(ok({ state: "none", username: null, note: null }));
    render(<OpenSubtitlesSettings />);
    expect(await screen.findByText("No account: downloads count for your internet address.")).toBeTruthy();
    const name = screen.getByLabelText("OpenSubtitles user name");
    await waitFor(() => expect(name.hasAttribute("disabled")).toBe(false));

    await user.type(name, "me");
    await user.type(screen.getByLabelText("OpenSubtitles password"), "secret pass");
    await user.click(screen.getByRole("button", { name: "Log in" }));
    expect(commands.setOpensubtitlesLogin).toHaveBeenCalledWith("me", "secret pass");
    expect(await screen.findByText(/Logged in as me/)).toBeTruthy();
    expect((screen.getByLabelText("OpenSubtitles password") as HTMLInputElement).value).toBe("");

    await user.click(screen.getByRole("button", { name: "Log out" }));
    expect(await screen.findByText("No account: downloads count for your internet address.")).toBeTruthy();
  });

  it("without a key the account cannot log in", async () => {
    render(<OpenSubtitlesSettings />);
    await screen.findByText("No account: downloads count for your internet address.");
    expect(screen.getByLabelText("OpenSubtitles user name").hasAttribute("disabled")).toBe(true);
    // It says why and stays reachable (G5); a click does nothing.
    const logIn = screen.getByRole("button", { name: "Log in: not possible. Save the API key first" });
    expect(logIn.getAttribute("aria-disabled")).toBe("true");
    expect(logIn.title).toBe("Save the API key first");
    fireEvent.click(logIn);
    expect(commands.setOpensubtitlesLogin).not.toHaveBeenCalled();
  });
});
