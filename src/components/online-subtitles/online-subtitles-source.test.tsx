import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { commands, type SubdlResult_Serialize, type SubdlSubtitle_Serialize } from "@/bindings";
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

function found(source: SubdlResult_Serialize["source"], release: string): SubdlResult_Serialize {
  const subtitle: SubdlSubtitle_Serialize = {
    releaseName: release,
    archiveName: "",
    url: source === "openSubtitles" ? "opensubtitles:1" : "/subtitle/1.zip",
    language: "EN",
    languageName: "english",
    hearingImpaired: false,
    fullSeason: false,
    season: null,
    episode: null,
    episodeFrom: null,
    episodeEnd: null,
    fps: null,
    author: null,
    releases: [],
    comment: null,
    hints: { forced: null, hearingImpaired: null, noHi: null },
    suggested: { forced: false, hearingImpaired: false },
    fits: false,
    covers: [],
    fitsPaths: [],
    source,
    fileId: null,
    foreignPartsOnly: false,
    moviehashMatch: false,
    machineTranslated: false,
    downloadCount: null,
  };
  return { ...empty(source), groups: [{ code: "EN", name: "English", subtitles: [subtitle] }], count: 1 };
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
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ source: "subdl", sendMoviehash: true, combined: false, both: false }));
    vi.mocked(commands.setOnlineSubtitlesSettings).mockImplementation((value) =>
      Promise.resolve(ok({ source: value.source ?? "subdl", sendMoviehash: value.sendMoviehash ?? true, combined: value.combined ?? false, both: value.both ?? false })),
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
    expect(commands.setOnlineSubtitlesSettings).toHaveBeenCalledWith({ source: "openSubtitles", sendMoviehash: true, combined: false, both: false });
    expect(await screen.findByText(/OpenSubtitles has no subtitles for this search/)).toBeTruthy();
    expect(commands.opensubtitlesSearch).toHaveBeenCalledWith(query, null, false);
    expect(screen.getByRole("button", { name: "OpenSubtitles" }).getAttribute("aria-pressed")).toBe("true");
    expect(commands.subdlSearch).toHaveBeenCalledTimes(1);
  });

  it("without an OpenSubtitles key it says so and leads to its settings", async () => {
    const user = userEvent.setup();
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ source: "openSubtitles", sendMoviehash: true, combined: false, both: false }));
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

  it("offers Both only with the setting, and then searches both services into one list (D190)", async () => {
    const user = userEvent.setup();
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(
      ok({ source: "subdl", sendMoviehash: true, combined: true, both: false }),
    );
    vi.mocked(commands.subdlSearch).mockResolvedValue(ok(found("subdl", "Film.SubDL")));
    vi.mocked(commands.opensubtitlesSearch).mockResolvedValue(ok(found("openSubtitles", "Film.OS")));
    renderTab();
    const both = await screen.findByRole("button", { name: "Both" });
    await waitFor(() => expect(both.hasAttribute("disabled")).toBe(false));
    await user.type(screen.getByPlaceholderText("Title, tmdb:ID or IMDb tt…"), "Film");
    await user.click(screen.getByRole("button", { name: "Search" }));
    await screen.findByText("Film.SubDL");
    expect(commands.opensubtitlesSearch).not.toHaveBeenCalled();

    await user.click(both);
    expect(commands.setOnlineSubtitlesSettings).toHaveBeenCalledWith({
      source: "subdl",
      sendMoviehash: true,
      combined: true,
      both: true,
    });
    const table = await screen.findByRole("table", { name: "SubDL and OpenSubtitles results" });
    expect(table.textContent).toContain("Film.SubDL");
    expect(table.textContent).toContain("Film.OS");
    expect(screen.getByRole("columnheader", { name: "Source" })).toBeTruthy();
    expect(commands.opensubtitlesSearch).toHaveBeenCalledTimes(1);
  });

  it("in a list from both, a service that fails says why and the other's results stay (D190)", async () => {
    const user = userEvent.setup();
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(
      ok({ source: "subdl", sendMoviehash: true, combined: true, both: true }),
    );
    vi.mocked(commands.subdlSearch).mockResolvedValue(ok(found("subdl", "Film.SubDL")));
    vi.mocked(commands.opensubtitlesSearch).mockResolvedValue({
      status: "error",
      error: { kind: "toolFailed", message: "OpenSubtitles does not answer." },
    } as Awaited<ReturnType<typeof commands.opensubtitlesSearch>>);
    renderTab();
    const both = await screen.findByRole("button", { name: "Both" });
    await waitFor(() => expect(both.hasAttribute("disabled")).toBe(false));
    expect(both.getAttribute("aria-pressed")).toBe("true");
    await user.type(screen.getByPlaceholderText("Title, tmdb:ID or IMDb tt…"), "Film");
    await user.click(screen.getByRole("button", { name: "Search" }));
    expect(await screen.findByText("OpenSubtitles: OpenSubtitles does not answer.")).toBeTruthy();
    expect(screen.getByText("Film.SubDL")).toBeTruthy();
  });

  it("without the setting there is no Both (D190)", async () => {
    renderTab();
    const subdl = await screen.findByRole("button", { name: "SubDL" });
    await waitFor(() => expect(subdl.hasAttribute("disabled")).toBe(false));
    expect(screen.queryByRole("button", { name: "Both" })).toBeNull();
  });

  it("before OpenSubtitles gave the downloads left it names the limit without an account (D189)", async () => {
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ source: "openSubtitles", sendMoviehash: true, combined: false, both: false }));
    vi.mocked(commands.opensubtitlesAccount).mockResolvedValue(ok(null));
    renderTab();
    expect(await screen.findByText(/Without an account up to 5 downloads a day/)).toBeTruthy();
  });

  it("says why the downloads left could not be read instead of hiding the line (D189)", async () => {
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ source: "openSubtitles", sendMoviehash: true, combined: false, both: false }));
    vi.mocked(commands.opensubtitlesAccount).mockResolvedValue({
      status: "error",
      error: { kind: "toolFailed", message: "OpenSubtitles refused the login." },
    } as Awaited<ReturnType<typeof commands.opensubtitlesAccount>>);
    renderTab();
    expect(await screen.findByText("OpenSubtitles refused the login.")).toBeTruthy();
    expect(screen.queryByText(/Without an account/)).toBeNull();
  });
});
