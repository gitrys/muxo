import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { commands, type OnlineSubtitles_Serialize } from "@/bindings";
import { OnlineSubtitlesSettings } from "./online-subtitles-settings";

vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  return {
    ...actual,
    commands: {
      ...actual.commands,
      subdlStatus: vi.fn(),
      opensubtitlesStatus: vi.fn(),
      subsourceStatus: vi.fn(),
      jimakuStatus: vi.fn(),
      onlineSubtitlesSettings: vi.fn(),
      setOnlineSubtitlesSettings: vi.fn(),
    },
  };
});

const ok = <T,>(data: T) => ({ status: "ok" as const, data });

function stored(over: Partial<OnlineSubtitles_Serialize>): OnlineSubtitles_Serialize {
  return { source: "subdl", sendMoviehash: true, combined: true, both: true, allSources: [], ...over };
}

describe("OnlineSubtitlesSettings (D196)", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    vi.mocked(commands.subdlStatus).mockResolvedValue(ok({ state: "saved", note: null }));
    vi.mocked(commands.opensubtitlesStatus).mockResolvedValue(ok({ state: "saved", note: null }));
    vi.mocked(commands.subsourceStatus).mockResolvedValue(ok({ state: "none", note: null }));
    vi.mocked(commands.jimakuStatus).mockResolvedValue(ok({ state: "saved", note: null }));
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok(stored({})));
    vi.mocked(commands.setOnlineSubtitlesSettings).mockImplementation((value) =>
      Promise.resolve(ok(stored({ ...value, allSources: value.allSources ?? [] }))),
    );
  });

  it("switches the list off, which also leaves All in the tab", async () => {
    const user = userEvent.setup();
    render(<OnlineSubtitlesSettings />);
    const all = await screen.findByRole("switch", { name: "All services in one list" });
    expect(all.getAttribute("aria-checked")).toBe("true");
    await user.click(all);
    expect(commands.setOnlineSubtitlesSettings).toHaveBeenCalledWith(stored({ combined: false, both: false }));
    await waitFor(() => expect(all.getAttribute("aria-checked")).toBe("false"));
    await waitFor(() => expect(screen.getByRole("checkbox", { name: /SubDL/ }).hasAttribute("disabled")).toBe(true));
  });

  it("ticks every service by default, says which lack a key, and keeps a choice", async () => {
    const user = userEvent.setup();
    render(<OnlineSubtitlesSettings />);
    const jimaku = await screen.findByRole("checkbox", { name: /Jimaku/ });
    await waitFor(() => expect(jimaku.hasAttribute("disabled")).toBe(false));
    const boxes = screen.getAllByRole("checkbox") as HTMLInputElement[];
    expect(boxes.map((b) => b.checked)).toEqual([true, true, true, true]);
    expect(screen.getByRole("checkbox", { name: /SubSource/ }).parentElement?.textContent).toContain("(no key)");
    await user.click(jimaku);
    expect(commands.setOnlineSubtitlesSettings).toHaveBeenCalledWith(
      stored({ allSources: ["subdl", "openSubtitles", "subSource"] }),
    );
  });

  it("keeps at least one service, and all of them again is the default", async () => {
    const user = userEvent.setup();
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok(stored({ allSources: ["jimaku"] })));
    render(<OnlineSubtitlesSettings />);
    const jimaku = (await screen.findByRole("checkbox", { name: /Jimaku/ })) as HTMLInputElement;
    await waitFor(() => expect(jimaku.checked).toBe(true));
    expect(jimaku.disabled).toBe(true);
    const subdl = screen.getByRole("checkbox", { name: /SubDL/ });
    await user.click(subdl);
    expect(commands.setOnlineSubtitlesSettings).toHaveBeenLastCalledWith(stored({ allSources: ["subdl", "jimaku"] }));
  });
});
