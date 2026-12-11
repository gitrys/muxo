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
      subsourceStatus: vi.fn(),
      subsourceSearch: vi.fn(),
      jimakuStatus: vi.fn(),
      jimakuSearch: vi.fn(),
      jimakuOpenPage: vi.fn(),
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
    url: source === "openSubtitles" ? "opensubtitles:1" : source === "subSource" ? "subsource:1" : "/subtitle/1.zip",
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

/** The list of services, once the setting was read. */
async function serviceList(): Promise<HTMLSelectElement> {
  const list = await screen.findByRole<HTMLSelectElement>("combobox", { name: "Search on" });
  await waitFor(() => expect(list.disabled).toBe(false));
  return list;
}

function renderTab(onOpenSettings = vi.fn(), sevenZip: boolean | null = true, onShowSevenZip = vi.fn()) {
  render(
    <OnlineSubtitlesTab
      active
      files={[]}
      request={null}
      isLocked={() => false}
      onShowSeason={() => {}}
      onOpenSettings={onOpenSettings}
      sevenZip={sevenZip}
      onShowSevenZip={onShowSevenZip}
      back={null}
    />,
  );
  return onOpenSettings;
}

describe("Online subtitles: SubDL or OpenSubtitles (D187)", () => {
  beforeEach(() => {
    vi.mocked(commands.subdlStatus).mockResolvedValue(ok({ state: "saved", note: null }));
    vi.mocked(commands.opensubtitlesStatus).mockResolvedValue(ok({ state: "saved", note: null }));
    vi.mocked(commands.subsourceStatus).mockResolvedValue(ok({ state: "saved", note: null }));
    vi.mocked(commands.subsourceSearch).mockResolvedValue(ok(empty("subSource")));
    vi.mocked(commands.jimakuStatus).mockResolvedValue(ok({ state: "saved", note: null }));
    vi.mocked(commands.jimakuSearch).mockResolvedValue(ok(empty("jimaku")));
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ source: "subdl", sendMoviehash: true, combined: false, both: false, allSources: [] }));
    vi.mocked(commands.setOnlineSubtitlesSettings).mockImplementation((value) =>
      Promise.resolve(ok({ source: value.source ?? "subdl", sendMoviehash: value.sendMoviehash ?? true, combined: value.combined ?? false, both: value.both ?? false, allSources: value.allSources ?? [] })),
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
    const list = await serviceList();
    expect(list.value).toBe("subdl");

    await user.type(screen.getByPlaceholderText("Title, tmdb:ID or IMDb tt…"), "Inception");
    await user.click(screen.getByRole("button", { name: "Search" }));
    expect(await screen.findByText(/SubDL has no subtitles for this search/)).toBeTruthy();
    expect(commands.subdlSearch).toHaveBeenCalledTimes(1);
    const query = vi.mocked(commands.subdlSearch).mock.calls[0][0];

    await user.selectOptions(list, "OpenSubtitles");
    expect(commands.setOnlineSubtitlesSettings).toHaveBeenCalledWith({ source: "openSubtitles", sendMoviehash: true, combined: false, both: false, allSources: [] });
    expect(await screen.findByText(/OpenSubtitles has no subtitles for this search/)).toBeTruthy();
    expect(commands.opensubtitlesSearch).toHaveBeenCalledWith(query, null, false);
    await waitFor(() => expect(list.value).toBe("openSubtitles"));
    expect(commands.subdlSearch).toHaveBeenCalledTimes(1);

    await user.selectOptions(list, "SubSource");
    expect(await screen.findByText(/SubSource has no subtitles for this search/)).toBeTruthy();
    expect(commands.subsourceSearch).toHaveBeenCalledWith(query, null, false);

    await user.selectOptions(list, "Jimaku");
    expect(await screen.findByText(/Jimaku has no subtitles for this search/)).toBeTruthy();
    expect(commands.jimakuSearch).toHaveBeenCalledWith(query, null, false);
  });

  it("without an OpenSubtitles key it says so and leads to its settings", async () => {
    const user = userEvent.setup();
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ source: "openSubtitles", sendMoviehash: true, combined: false, both: false, allSources: [] }));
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
    const list = await serviceList();
    expect(screen.queryByText(/Downloads left today/)).toBeNull();
    await user.selectOptions(list, "OpenSubtitles");
    expect(await screen.findByText("Downloads left today 3 / 20 · account me")).toBeTruthy();
  });

  it("offers All only with the setting, and then searches the services with a key into one list (D190, D196)", async () => {
    const user = userEvent.setup();
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(
      ok({ source: "subdl", sendMoviehash: true, combined: true, both: false, allSources: [] }),
    );
    vi.mocked(commands.subdlSearch).mockResolvedValue(ok(found("subdl", "Film.SubDL")));
    vi.mocked(commands.opensubtitlesSearch).mockResolvedValue(ok(found("openSubtitles", "Film.OS")));
    renderTab();
    const list = await serviceList();
    expect(screen.getByRole("option", { name: "All" })).toBeTruthy();
    await user.type(screen.getByPlaceholderText("Title, tmdb:ID or IMDb tt…"), "Film");
    await user.click(screen.getByRole("button", { name: "Search" }));
    await screen.findByText("Film.SubDL");
    expect(commands.opensubtitlesSearch).not.toHaveBeenCalled();

    await user.selectOptions(list, "All");
    expect(commands.setOnlineSubtitlesSettings).toHaveBeenCalledWith({
      source: "subdl",
      sendMoviehash: true,
      combined: true,
      both: true,
      allSources: [],
    });
    const table = await screen.findByRole("table", { name: "SubDL and OpenSubtitles results" });
    expect(table.textContent).toContain("Film.SubDL");
    expect(table.textContent).toContain("Film.OS");
    expect(screen.getByRole("columnheader", { name: "Source" })).toBeTruthy();
    expect(commands.opensubtitlesSearch).toHaveBeenCalledTimes(1);
  });

  it("in a list from several, a service that fails says why and the others' results stay (D190)", async () => {
    const user = userEvent.setup();
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(
      ok({ source: "subdl", sendMoviehash: true, combined: true, both: true, allSources: [] }),
    );
    vi.mocked(commands.subdlSearch).mockResolvedValue(ok(found("subdl", "Film.SubDL")));
    vi.mocked(commands.opensubtitlesSearch).mockResolvedValue({
      status: "error",
      error: { kind: "toolFailed", message: "OpenSubtitles does not answer." },
    } as Awaited<ReturnType<typeof commands.opensubtitlesSearch>>);
    renderTab();
    const list = await serviceList();
    expect(list.value).toBe("all");
    await user.type(screen.getByPlaceholderText("Title, tmdb:ID or IMDb tt…"), "Film");
    await user.click(screen.getByRole("button", { name: "Search" }));
    expect(await screen.findByText("OpenSubtitles: OpenSubtitles does not answer.")).toBeTruthy();
    expect(screen.getByText("Film.SubDL")).toBeTruthy();
  });

  it("All searches only the services chosen in Settings (D196)", async () => {
    const user = userEvent.setup();
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(
      ok({ source: "subdl", sendMoviehash: true, combined: true, both: true, allSources: ["subdl", "subSource"] }),
    );
    vi.mocked(commands.subdlSearch).mockResolvedValue(ok(found("subdl", "Film.SubDL")));
    vi.mocked(commands.subsourceSearch).mockResolvedValue(ok(found("subSource", "Film.SS")));
    renderTab();
    await serviceList();
    await user.type(screen.getByPlaceholderText("Title, tmdb:ID or IMDb tt…"), "Film");
    await user.click(screen.getByRole("button", { name: "Search" }));
    const table = await screen.findByRole("table", { name: "SubDL and SubSource results" });
    expect(table.textContent).toContain("Film.SS");
    expect(commands.opensubtitlesSearch).not.toHaveBeenCalled();
    expect(commands.jimakuSearch).not.toHaveBeenCalled();
  });

  it("a service chosen for All without a key says so (D196)", async () => {
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(
      ok({ source: "subdl", sendMoviehash: true, combined: true, both: true, allSources: ["subdl", "subSource"] }),
    );
    vi.mocked(commands.subsourceStatus).mockResolvedValue(ok({ state: "none", note: null }));
    renderTab();
    expect(await screen.findByText("SubSource needs an API key")).toBeTruthy();
    expect(screen.getByText(/Until then only the others are searched/)).toBeTruthy();
  });

  it("without the setting there is no All (D190)", async () => {
    renderTab();
    await serviceList();
    expect(screen.queryByRole("option", { name: "All" })).toBeNull();
    const names = screen.getAllByRole("option").map((o) => o.textContent);
    expect(names).toEqual(["SubDL", "OpenSubtitles", "SubSource", "Jimaku"]);
  });

  it("without a SubSource key it says where the key comes from and leads to its settings (D194)", async () => {
    const user = userEvent.setup();
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ source: "subSource", sendMoviehash: true, combined: false, both: false, allSources: [] }));
    vi.mocked(commands.subsourceStatus).mockResolvedValue(ok({ state: "none", note: null }));
    const open = renderTab();
    expect(await screen.findByText("SubSource needs an API key")).toBeTruthy();
    expect(screen.getByText(/API tab of your account on subsource.net/)).toBeTruthy();
    await user.click(screen.getByRole("button", { name: "Open Settings › SubSource" }));
    expect(open).toHaveBeenCalledWith("subSource");
    expect(commands.subsourceSearch).not.toHaveBeenCalled();
  });

  it("Jimaku says why it was not asked when Japanese is not chosen (D195)", async () => {
    const user = userEvent.setup();
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ source: "jimaku", sendMoviehash: true, combined: false, both: false, allSources: [] }));
    vi.mocked(commands.jimakuSearch).mockResolvedValue(
      ok({ ...empty("jimaku"), requestsUsed: 0, note: "Jimaku has Japanese subtitles for anime only: choose Japanese among the languages to search it." }),
    );
    renderTab();
    await serviceList();
    await user.type(screen.getByPlaceholderText("Title, tmdb:ID or IMDb tt…"), "Frieren");
    await user.click(screen.getByRole("button", { name: "Search" }));
    expect(await screen.findByText(/choose Japanese among the languages/)).toBeTruthy();
  });

  it("without a Jimaku key it leads to its settings (D195)", async () => {
    const user = userEvent.setup();
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ source: "jimaku", sendMoviehash: true, combined: false, both: false, allSources: [] }));
    vi.mocked(commands.jimakuStatus).mockResolvedValue(ok({ state: "none", note: null }));
    const open = renderTab();
    expect(await screen.findByText("Jimaku needs an API key")).toBeTruthy();
    await user.click(screen.getByRole("button", { name: "Open Settings › Jimaku" }));
    expect(open).toHaveBeenCalledWith("jimaku");
    expect(commands.jimakuSearch).not.toHaveBeenCalled();
  });

  it("without 7-Zip a RAR from Jimaku is blocked up front and leads to 7-Zip or to Jimaku (D198)", async () => {
    const user = userEvent.setup();
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ source: "jimaku", sendMoviehash: true, combined: false, both: false, allSources: [] }));
    const rar = found("jimaku", "Frieren 01");
    const subtitle = { ...rar.groups[0].subtitles[0], archiveName: "Frieren.rar", url: "https://jimaku.cc/entry/7/download/Frieren.rar" };
    vi.mocked(commands.jimakuSearch).mockResolvedValue(ok({ ...rar, groups: [{ ...rar.groups[0], subtitles: [subtitle] }] }));
    vi.mocked(commands.jimakuOpenPage).mockResolvedValue(ok(null));
    const showSevenZip = vi.fn();
    renderTab(vi.fn(), false, showSevenZip);
    await serviceList();
    await user.type(screen.getByPlaceholderText("Title, tmdb:ID or IMDb tt…"), "Frieren");
    await user.click(screen.getByRole("button", { name: "Search" }));
    await user.click(await screen.findByText("Frieren 01"));

    const adds = await screen.findAllByRole<HTMLButtonElement>("button", { name: "Add to file" });
    for (const add of adds) {
      expect(add.disabled).toBe(true);
      expect(add.title).toMatch(/Needs 7-Zip/);
    }
    for (const exp of screen.getAllByRole<HTMLButtonElement>("button", { name: "Export…" })) expect(exp.disabled).toBe(true);

    await user.click(await screen.findByRole("button", { name: "Show 7-Zip" }));
    expect(showSevenZip).toHaveBeenCalledTimes(1);
    await user.click(screen.getByRole("button", { name: "Open on Jimaku" }));
    expect(commands.jimakuOpenPage).toHaveBeenCalledWith("https://jimaku.cc/entry/7/download/Frieren.rar");
  });

  it("with 7-Zip a RAR from Jimaku can be taken like any file (D197, D198)", async () => {
    const user = userEvent.setup();
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ source: "jimaku", sendMoviehash: true, combined: false, both: false, allSources: [] }));
    const rar = found("jimaku", "Frieren 01");
    const subtitle = { ...rar.groups[0].subtitles[0], archiveName: "Frieren.rar", url: "https://jimaku.cc/entry/7/download/Frieren.rar" };
    vi.mocked(commands.jimakuSearch).mockResolvedValue(ok({ ...rar, groups: [{ ...rar.groups[0], subtitles: [subtitle] }] }));
    renderTab(vi.fn(), true);
    await serviceList();
    await user.type(screen.getByPlaceholderText("Title, tmdb:ID or IMDb tt…"), "Frieren");
    await user.click(screen.getByRole("button", { name: "Search" }));
    await user.click(await screen.findByText("Frieren 01"));
    const exports = await screen.findAllByRole<HTMLButtonElement>("button", { name: "Export…" });
    // Not blocked for 7-Zip (without a searched file other reasons may still apply).
    for (const exp of exports) expect(exp.title).not.toMatch(/7-Zip/);
    expect(screen.queryByRole("button", { name: "Show 7-Zip" })).toBeNull();
  });

  it("a title SubSource matched is searched again at SubSource, by its id (D194)", async () => {
    const user = userEvent.setup();
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ source: "subSource", sendMoviehash: true, combined: false, both: false, allSources: [] }));
    vi.mocked(commands.subsourceSearch).mockResolvedValue(
      ok({
        ...found("subSource", "Show.S01E01.WEB"),
        titles: [
          { sdId: 20, name: "Show · Season 1", year: 2020, type: "tv", imdbId: null, tmdbId: 1399, source: "subSource" },
          { sdId: 21, name: "Show · Season 2", year: 2021, type: "tv", imdbId: null, tmdbId: 1399, source: "subSource" },
        ],
      }),
    );
    renderTab();
    await serviceList();
    await user.type(screen.getByPlaceholderText("Title, tmdb:ID or IMDb tt…"), "Show");
    await user.click(screen.getByRole("button", { name: "Search" }));
    await user.click(await screen.findByRole("button", { name: /Show · Season 2/ }));
    await waitFor(() => expect(commands.subsourceSearch).toHaveBeenCalledTimes(2));
    expect(vi.mocked(commands.subsourceSearch).mock.calls[1][0].sdId).toBe(21);
    expect(commands.subdlSearch).not.toHaveBeenCalled();
  });

  it("before OpenSubtitles gave the downloads left it names the limit without an account (D189)", async () => {
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ source: "openSubtitles", sendMoviehash: true, combined: false, both: false, allSources: [] }));
    vi.mocked(commands.opensubtitlesAccount).mockResolvedValue(ok(null));
    renderTab();
    expect(await screen.findByText(/Without an account up to 5 downloads a day/)).toBeTruthy();
  });

  it("says why the downloads left could not be read instead of hiding the line (D189)", async () => {
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ source: "openSubtitles", sendMoviehash: true, combined: false, both: false, allSources: [] }));
    vi.mocked(commands.opensubtitlesAccount).mockResolvedValue({
      status: "error",
      error: { kind: "toolFailed", message: "OpenSubtitles refused the login." },
    } as Awaited<ReturnType<typeof commands.opensubtitlesAccount>>);
    renderTab();
    expect(await screen.findByText("OpenSubtitles refused the login.")).toBeTruthy();
    expect(screen.queryByText(/Without an account/)).toBeNull();
  });
});
