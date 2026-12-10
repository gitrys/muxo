import { render, screen, waitFor } from "@testing-library/react";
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
    },
  };
});

const ok = <T,>(data: T) => ({ status: "ok" as const, data });

describe("OpenSubtitlesSettings (D187)", () => {
  beforeEach(() => {
    vi.mocked(commands.opensubtitlesStatus).mockResolvedValue(ok({ state: "none", note: null }));
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ source: "subdl", sendMoviehash: true }));
    vi.mocked(commands.setOnlineSubtitlesSettings).mockImplementation((value) =>
      Promise.resolve(ok({ source: value.source ?? "subdl", sendMoviehash: value.sendMoviehash ?? true })),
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
    expect(commands.setOnlineSubtitlesSettings).toHaveBeenCalledWith({ source: "subdl", sendMoviehash: false });
    await waitFor(() => expect(hash.getAttribute("aria-checked")).toBe("false"));
  });
});
