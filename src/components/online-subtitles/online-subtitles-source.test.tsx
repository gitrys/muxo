import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { commands, type SubdlResult_Serialize } from "@/bindings";
import { OnlineSubtitlesTab } from "./online-subtitles-tab";

vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  return {
    ...actual,
    commands: {
      ...actual.commands,
      subdlStatus: vi.fn(),
      opensubtitlesStatus: vi.fn(),
      onlineSubtitlesSettings: vi.fn(),
      setOnlineSubtitlesSettings: vi.fn(),
      subdlFiles: vi.fn(),
      subdlAccount: vi.fn(),
      subdlSearch: vi.fn(),
      opensubtitlesSearch: vi.fn(),
      opensubtitlesAccount: vi.fn(),
      collapsedGroups: vi.fn(),
      setCollapsedGroups: vi.fn(),
    },
  };
});

const ok = <T,>(data: T) => ({ status: "ok" as const, data });

function empty(source: SubdlResult_Serialize["source"]): SubdlResult_Serialize {
  return {
    source,
    titles: [],
    groups: [],
    count: 0,
    totalPages: 1,
    pagesLoaded: 1,
    partial: null,
    cachedAtMs: null,
    note: null,
    requestsUsed: 1,
    account: null,
  };
}

function renderTab(onOpenSettings = vi.fn()) {
  render(
    <OnlineSubtitlesTab
      active
      files={[]}
      request={null}
      isLocked={() => false}
      onShowSeason={() => {}}
      onOpenSettings={onOpenSettings}
      back={null}
    />,
  );
  return onOpenSettings;
}

describe("Online subtitles: SubDL or OpenSubtitles (D187)", () => {
  beforeEach(() => {
    vi.mocked(commands.subdlStatus).mockResolvedValue(ok({ state: "saved", note: null }));
    vi.mocked(commands.opensubtitlesStatus).mockResolvedValue(ok({ state: "saved", note: null }));
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ source: "subdl", sendMoviehash: true }));
    vi.mocked(commands.setOnlineSubtitlesSettings).mockImplementation((value) =>
      Promise.resolve(ok({ source: value.source ?? "subdl", sendMoviehash: value.sendMoviehash ?? true })),
    );
    vi.mocked(commands.subdlFiles).mockResolvedValue(ok([]));
    vi.mocked(commands.subdlAccount).mockReturnValue(new Promise(() => {}));
    vi.mocked(commands.collapsedGroups).mockResolvedValue(ok([]));
    vi.mocked(commands.subdlSearch).mockResolvedValue(ok(empty("subdl")));
    vi.mocked(commands.opensubtitlesSearch).mockResolvedValue(ok(empty("openSubtitles")));
    vi.mocked(commands.opensubtitlesAccount).mockResolvedValue(
      ok({ remaining: 3, allowed: 20, resetAt: null, username: "me", vip: false }),
    );
  });

  it("switching the service sends the search shown to the other one and keeps the choice", async () => {
    const user = userEvent.setup();
    renderTab();
    const subdl = await screen.findByRole("button", { name: "SubDL" });
    await waitFor(() => expect(subdl.hasAttribute("disabled")).toBe(false));
    expect(subdl.getAttribute("aria-pressed")).toBe("true");

    await user.type(screen.getByPlaceholderText("Title, tmdb:ID or IMDb tt…"), "Inception");
    await user.click(screen.getByRole("button", { name: "Search" }));
    expect(await screen.findByText(/SubDL has no subtitles for this search/)).toBeTruthy();
    expect(commands.subdlSearch).toHaveBeenCalledTimes(1);
    const query = vi.mocked(commands.subdlSearch).mock.calls[0][0];

    await user.click(screen.getByRole("button", { name: "OpenSubtitles" }));
    expect(commands.setOnlineSubtitlesSettings).toHaveBeenCalledWith({ source: "openSubtitles", sendMoviehash: true });
    expect(await screen.findByText(/OpenSubtitles has no subtitles for this search/)).toBeTruthy();
    expect(commands.opensubtitlesSearch).toHaveBeenCalledWith(query, null, false);
    expect(screen.getByRole("button", { name: "OpenSubtitles" }).getAttribute("aria-pressed")).toBe("true");
    expect(commands.subdlSearch).toHaveBeenCalledTimes(1);
  });

  it("without an OpenSubtitles key it says so and leads to its settings", async () => {
    const user = userEvent.setup();
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ source: "openSubtitles", sendMoviehash: true }));
    vi.mocked(commands.opensubtitlesStatus).mockResolvedValue(ok({ state: "none", note: null }));
    const open = renderTab();
    expect(await screen.findByText("OpenSubtitles needs an API key")).toBeTruthy();
    await user.click(screen.getByRole("button", { name: "Open Settings › OpenSubtitles" }));
    expect(open).toHaveBeenCalledWith("openSubtitles");
    expect(commands.opensubtitlesSearch).not.toHaveBeenCalled();
  });

  it("shows OpenSubtitles' downloads left only while it is chosen", async () => {
    const user = userEvent.setup();
    renderTab();
    const subdl = await screen.findByRole("button", { name: "SubDL" });
    await waitFor(() => expect(subdl.hasAttribute("disabled")).toBe(false));
    expect(screen.queryByText(/Downloads left today/)).toBeNull();
    await user.click(screen.getByRole("button", { name: "OpenSubtitles" }));
    expect(await screen.findByText("Downloads left today 3 / 20 · account me")).toBeTruthy();
  });
});
