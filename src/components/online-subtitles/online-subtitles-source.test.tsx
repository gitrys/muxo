import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { commands, type LibraryFile_Serialize, type SubdlResult_Serialize, type SubdlSubtitle_Serialize } from "@/bindings";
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
      jimakuDownload: vi.fn(),
      onlineSubtitlesSettings: vi.fn(),
      setOnlineSubtitlesSettings: vi.fn(),
      subdlFiles: vi.fn(),
      subdlAccount: vi.fn(),
      subdlSearch: vi.fn(),
      opensubtitlesSearch: vi.fn(),
      opensubtitlesAccount: vi.fn(),
      allLanguages: vi.fn(),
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

/** The button of the service list, once the setting was read (D199). */
async function serviceList(): Promise<HTMLButtonElement> {
  const list = await screen.findByRole<HTMLButtonElement>("button", { name: "Search on" });
  await waitFor(() => expect(list.disabled).toBe(false));
  return list;
}

type User = ReturnType<typeof userEvent.setup>;

/** Clicks a service's name in the list: only that one is searched. */
async function pickOnly(user: User, name: string) {
  await user.click(await serviceList());
  await user.click(await screen.findByRole("button", { name: new RegExp(`^${name}`) }));
}

/** Ticks or unticks a service in the list, which stays open. */
async function tick(user: User, name: string) {
  if (screen.queryByRole("group", { name: "Services to search" }) === null) await user.click(await serviceList());
  await user.click(await screen.findByRole("checkbox", { name: `Search ${name}` }));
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
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ sources: ["subdl"], sendMoviehash: true }));
    vi.mocked(commands.setOnlineSubtitlesSettings).mockImplementation((value) =>
      Promise.resolve(ok({ sources: value.sources ?? ["subdl"], sendMoviehash: value.sendMoviehash ?? true })),
    );
    vi.mocked(commands.subdlFiles).mockResolvedValue(ok([]));
    vi.mocked(commands.subdlAccount).mockReturnValue(new Promise(() => {}));
    vi.mocked(commands.allLanguages).mockResolvedValue(ok([{ code: "de", name: "German" }, { code: "en", name: "English" }]));
    vi.mocked(commands.collapsedGroups).mockResolvedValue(ok([]));
    vi.mocked(commands.subdlSearch).mockResolvedValue(ok(empty("subdl")));
    vi.mocked(commands.opensubtitlesSearch).mockResolvedValue(ok(empty("openSubtitles")));
    vi.mocked(commands.opensubtitlesAccount).mockResolvedValue(
      ok({ remaining: 3, allowed: 20, resetAt: null, username: "me", vip: false }),
    );
  });

  it("a click on a service's name sends the search shown to it alone and keeps the choice (D187, D199)", async () => {
    const user = userEvent.setup();
    renderTab();
    const list = await serviceList();
    expect(list.textContent).toBe("SubDL");

    await user.type(screen.getByPlaceholderText("Title, tmdb:ID or IMDb tt…"), "Inception");
    await user.click(screen.getByRole("button", { name: "Search" }));
    expect(await screen.findByText(/SubDL has no subtitles for this search/)).toBeTruthy();
    expect(commands.subdlSearch).toHaveBeenCalledTimes(1);
    const query = vi.mocked(commands.subdlSearch).mock.calls[0][0];

    await pickOnly(user, "OpenSubtitles");
    expect(commands.setOnlineSubtitlesSettings).toHaveBeenCalledWith({ sources: ["openSubtitles"], sendMoviehash: true });
    expect(await screen.findByText(/OpenSubtitles has no subtitles for this search/)).toBeTruthy();
    expect(commands.opensubtitlesSearch).toHaveBeenCalledWith(query, null, false);
    await waitFor(() => expect(list.textContent).toBe("OpenSubtitles"));
    expect(screen.queryByRole("group", { name: "Services to search" })).toBeNull();
    expect(commands.subdlSearch).toHaveBeenCalledTimes(1);

    await pickOnly(user, "SubSource");
    expect(await screen.findByText(/SubSource has no subtitles for this search/)).toBeTruthy();
    expect(commands.subsourceSearch).toHaveBeenCalledWith(query, null, false);

    await pickOnly(user, "Jimaku");
    expect(await screen.findByText(/Jimaku has no subtitles for this search/)).toBeTruthy();
    expect(commands.jimakuSearch).toHaveBeenCalledWith(query, null, false);
  });

  it("says which searched language has no result (D225)", async () => {
    const user = userEvent.setup();
    vi.mocked(commands.subdlSearch).mockResolvedValue(ok(found("subdl", "Film.SubDL")));
    renderTab();
    await serviceList();
    const add = screen.getByRole("textbox", { name: /language/i });
    await user.type(add, "de{Enter}");
    await user.type(add, "en{Enter}");
    await user.type(screen.getByPlaceholderText("Title, tmdb:ID or IMDb tt…"), "Film");
    await user.click(screen.getByRole("button", { name: "Search" }));
    expect(await screen.findByText("No results in German.")).toBeTruthy();
    expect(vi.mocked(commands.subdlSearch).mock.calls[0][0].languages).toEqual(["DE", "EN"]);
  });

  // Jimaku with a season no title names (D242): the only title could not be chosen.
  it("offers every title when nothing was listed for one", async () => {
    const user = userEvent.setup();
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ sources: ["jimaku"], sendMoviehash: true }));
    vi.mocked(commands.jimakuSearch).mockResolvedValue(
      ok({
        ...empty("jimaku"),
        totalPages: 0,
        pagesLoaded: 0,
        note: "Jimaku does not say which title is season 2: choose it below to see its files.",
        titles: [{ sdId: 7, name: "Frieren", year: null, type: "tv", imdbId: null, tmdbId: null, source: "jimaku" }],
      }),
    );
    renderTab();
    await serviceList();
    await user.type(screen.getByPlaceholderText("Title, tmdb:ID or IMDb tt…"), "Frieren");
    await user.click(screen.getByRole("button", { name: "Search" }));
    await user.click(await screen.findByRole("button", { name: "Frieren" }));
    await waitFor(() => expect(vi.mocked(commands.jimakuSearch).mock.lastCall?.[0].sdId).toBe(7));
  });

  it("without an OpenSubtitles key it says so and leads to its settings", async () => {
    const user = userEvent.setup();
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ sources: ["openSubtitles"], sendMoviehash: true }));
    vi.mocked(commands.opensubtitlesStatus).mockResolvedValue(ok({ state: "none", note: null }));
    const open = renderTab();
    expect(await screen.findByText("OpenSubtitles needs an API key")).toBeTruthy();
    await user.click(screen.getByRole("button", { name: "Open Settings › OpenSubtitles" }));
    expect(open).toHaveBeenCalledWith("openSubtitles");
    expect(commands.opensubtitlesSearch).not.toHaveBeenCalled();
  });

  it("shows OpenSubtitles' downloads left only while it is searched", async () => {
    const user = userEvent.setup();
    renderTab();
    await serviceList();
    expect(screen.queryByText(/Downloads left today/)).toBeNull();
    await pickOnly(user, "OpenSubtitles");
    expect(await screen.findByText("Downloads left today 3 / 20 · account me")).toBeTruthy();
  });

  it("ticking a second service searches both into one list, and the button says how many (D190, D199)", async () => {
    const user = userEvent.setup();
    vi.mocked(commands.subdlSearch).mockResolvedValue(ok(found("subdl", "Film.SubDL")));
    vi.mocked(commands.opensubtitlesSearch).mockResolvedValue(ok(found("openSubtitles", "Film.OS")));
    renderTab();
    const list = await serviceList();
    await user.type(screen.getByPlaceholderText("Title, tmdb:ID or IMDb tt…"), "Film");
    await user.click(screen.getByRole("button", { name: "Search" }));
    await screen.findByText("Film.SubDL");
    expect(commands.opensubtitlesSearch).not.toHaveBeenCalled();

    await tick(user, "OpenSubtitles");
    expect(commands.setOnlineSubtitlesSettings).toHaveBeenCalledWith({ sources: ["subdl", "openSubtitles"], sendMoviehash: true });
    expect(screen.getByRole("group", { name: "Services to search" })).toBeTruthy();
    const table = await screen.findByRole("table", { name: "SubDL and OpenSubtitles results" });
    expect(table.textContent).toContain("Film.SubDL");
    expect(table.textContent).toContain("Film.OS");
    expect(screen.getByRole("columnheader", { name: "Source" })).toBeTruthy();
    expect(commands.opensubtitlesSearch).toHaveBeenCalledTimes(1);
    await waitFor(() => expect(list.textContent).toBe("2 of 4"));
  });

  it("the last ticked service cannot be unticked (D199)", async () => {
    const user = userEvent.setup();
    renderTab();
    await user.click(await serviceList());
    const subdl = await screen.findByRole<HTMLInputElement>("checkbox", { name: "Search SubDL" });
    expect(subdl.checked).toBe(true);
    expect(subdl.disabled).toBe(true);
    const names = screen.getAllByRole("checkbox").map((c) => c.getAttribute("aria-label"));
    expect(names).toEqual(["Search SubDL", "Search OpenSubtitles", "Search SubSource", "Search Jimaku"]);
  });

  it("in a list from several, a service that fails says why and the others' results stay (D190)", async () => {
    const user = userEvent.setup();
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ sources: ["subdl", "openSubtitles"], sendMoviehash: true }));
    vi.mocked(commands.subdlSearch).mockResolvedValue(ok(found("subdl", "Film.SubDL")));
    vi.mocked(commands.opensubtitlesSearch).mockResolvedValue({
      status: "error",
      error: { kind: "toolFailed", message: "OpenSubtitles does not answer." },
    } as Awaited<ReturnType<typeof commands.opensubtitlesSearch>>);
    renderTab();
    const list = await serviceList();
    expect(list.textContent).toBe("2 of 4");
    await user.type(screen.getByPlaceholderText("Title, tmdb:ID or IMDb tt…"), "Film");
    await user.click(screen.getByRole("button", { name: "Search" }));
    expect(await screen.findByText("OpenSubtitles: OpenSubtitles does not answer.")).toBeTruthy();
    expect(screen.getByText("Film.SubDL")).toBeTruthy();
  });

  it("several services: only those ticked are searched, Jimaku only for Japanese (D196, D199)", async () => {
    const user = userEvent.setup();
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ sources: ["subdl", "subSource", "jimaku"], sendMoviehash: true }));
    vi.mocked(commands.subdlSearch).mockResolvedValue(ok(found("subdl", "Film.SubDL")));
    vi.mocked(commands.subsourceSearch).mockResolvedValue(ok(found("subSource", "Film.SS")));
    renderTab();
    await serviceList();
    await user.type(screen.getByPlaceholderText("Title, tmdb:ID or IMDb tt…"), "Film");
    await user.click(screen.getByRole("button", { name: "Search" }));
    const table = await screen.findByRole("table", { name: "SubDL and SubSource results" });
    expect(table.textContent).toContain("Film.SS");
    expect(commands.opensubtitlesSearch).not.toHaveBeenCalled();
    // No language chosen means any language, so Jimaku is asked too.
    expect(commands.jimakuSearch).toHaveBeenCalledTimes(1);
  });

  it("a ticked service without a key is marked and says so (D196, D199)", async () => {
    const user = userEvent.setup();
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ sources: ["subdl", "subSource"], sendMoviehash: true }));
    vi.mocked(commands.subsourceStatus).mockResolvedValue(ok({ state: "none", note: null }));
    renderTab();
    expect(await screen.findByText("SubSource needs an API key")).toBeTruthy();
    expect(screen.getByText(/Until then only the others are searched/)).toBeTruthy();
    await user.click(await serviceList());
    expect(screen.getByRole("button", { name: /^SubSource.*no key/ })).toBeTruthy();
  });

  it("without a SubSource key it says where the key comes from and leads to its settings (D194)", async () => {
    const user = userEvent.setup();
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ sources: ["subSource"], sendMoviehash: true }));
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
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ sources: ["jimaku"], sendMoviehash: true }));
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
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ sources: ["jimaku"], sendMoviehash: true }));
    vi.mocked(commands.jimakuStatus).mockResolvedValue(ok({ state: "none", note: null }));
    const open = renderTab();
    expect(await screen.findByText("Jimaku needs an API key")).toBeTruthy();
    await user.click(screen.getByRole("button", { name: "Open Settings › Jimaku" }));
    expect(open).toHaveBeenCalledWith("jimaku");
    expect(commands.jimakuSearch).not.toHaveBeenCalled();
  });

  it("without 7-Zip a RAR from Jimaku is blocked up front and leads to 7-Zip or to Jimaku (D198)", async () => {
    const user = userEvent.setup();
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ sources: ["jimaku"], sendMoviehash: true }));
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

    // Blocked with the reason in the tooltip and the name, still reachable (G5).
    const adds = await screen.findAllByRole<HTMLButtonElement>("button", { name: /^Add to file: not possible\. Needs 7-Zip/ });
    for (const add of adds) {
      expect(add.getAttribute("aria-disabled")).toBe("true");
      expect(add.title).toMatch(/Needs 7-Zip/);
    }
    const exports = screen.getAllByRole<HTMLButtonElement>("button", { name: /^Export…: not possible\. Needs 7-Zip/ });
    expect(exports.length).toBeGreaterThan(0);
    for (const exp of exports) expect(exp.getAttribute("aria-disabled")).toBe("true");
    await user.click(adds[0]);
    expect(commands.jimakuDownload).not.toHaveBeenCalled();

    await user.click(await screen.findByRole("button", { name: "Show 7-Zip" }));
    expect(showSevenZip).toHaveBeenCalledTimes(1);
    await user.click(screen.getByRole("button", { name: "Open on Jimaku" }));
    expect(commands.jimakuOpenPage).toHaveBeenCalledWith("https://jimaku.cc/entry/7/download/Frieren.rar");
  });

  it("with 7-Zip a RAR from Jimaku can be taken like any file (D197, D198)", async () => {
    const user = userEvent.setup();
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ sources: ["jimaku"], sendMoviehash: true }));
    const rar = found("jimaku", "Frieren 01");
    const subtitle = { ...rar.groups[0].subtitles[0], archiveName: "Frieren.rar", url: "https://jimaku.cc/entry/7/download/Frieren.rar" };
    vi.mocked(commands.jimakuSearch).mockResolvedValue(ok({ ...rar, groups: [{ ...rar.groups[0], subtitles: [subtitle] }] }));
    renderTab(vi.fn(), true);
    await serviceList();
    await user.type(screen.getByPlaceholderText("Title, tmdb:ID or IMDb tt…"), "Frieren");
    await user.click(screen.getByRole("button", { name: "Search" }));
    await user.click(await screen.findByText("Frieren 01"));
    const exports = await screen.findAllByRole<HTMLButtonElement>("button", { name: /^Export…/ });
    // Not blocked for 7-Zip (without a searched file other reasons may still apply).
    for (const exp of exports) expect(exp.title).not.toMatch(/7-Zip/);
    expect(screen.queryByRole("button", { name: "Show 7-Zip" })).toBeNull();
  });

  it("a title SubSource matched is searched again at SubSource, by its id (D194)", async () => {
    const user = userEvent.setup();
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ sources: ["subSource"], sendMoviehash: true }));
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
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ sources: ["openSubtitles"], sendMoviehash: true }));
    vi.mocked(commands.opensubtitlesAccount).mockResolvedValue(ok(null));
    renderTab();
    expect(await screen.findByText(/Without an account up to 5 downloads a day/)).toBeTruthy();
  });

  it("says why the downloads left could not be read instead of hiding the line (D189)", async () => {
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ sources: ["openSubtitles"], sendMoviehash: true }));
    vi.mocked(commands.opensubtitlesAccount).mockResolvedValue({
      status: "error",
      error: { kind: "toolFailed", message: "OpenSubtitles refused the login." },
    } as Awaited<ReturnType<typeof commands.opensubtitlesAccount>>);
    renderTab();
    expect(await screen.findByText("OpenSubtitles refused the login.")).toBeTruthy();
    expect(screen.queryByText(/Without an account/)).toBeNull();
  });
});

describe("Online subtitles: results by language (W6, W7, D208)", () => {
  beforeEach(() => {
    vi.mocked(commands.subdlStatus).mockResolvedValue(ok({ state: "saved", note: null }));
    vi.mocked(commands.opensubtitlesStatus).mockResolvedValue(ok({ state: "saved", note: null }));
    vi.mocked(commands.subsourceStatus).mockResolvedValue(ok({ state: "saved", note: null }));
    vi.mocked(commands.jimakuStatus).mockResolvedValue(ok({ state: "saved", note: null }));
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ sources: ["subdl"], sendMoviehash: true }));
    vi.mocked(commands.subdlFiles).mockResolvedValue(ok([]));
    vi.mocked(commands.subdlAccount).mockReturnValue(new Promise(() => {}));
    vi.mocked(commands.collapsedGroups).mockResolvedValue(ok([]));
  });

  it("has no language column, and the language chips show only the languages picked", async () => {
    const english = found("subdl", "Film.EN");
    const german = found("subdl", "Film.DE").groups[0];
    const result: SubdlResult_Serialize = {
      ...english,
      groups: [
        ...english.groups,
        {
          code: "DE",
          name: "German",
          subtitles: [{ ...german.subtitles[0], url: "/subtitle/2.zip", language: "DE", languageName: "german" }],
        },
      ],
      count: 2,
    };
    vi.mocked(commands.subdlSearch).mockResolvedValue(ok(result));
    const user = userEvent.setup();
    renderTab();
    await serviceList();
    await user.type(screen.getByPlaceholderText("Title, tmdb:ID or IMDb tt…"), "Film");
    await user.click(screen.getByRole("button", { name: "Search" }));
    expect(await screen.findByText("Film.DE")).toBeTruthy();
    expect(screen.queryByRole("columnheader", { name: "Lang" })).toBeNull();

    const chips = screen.getByRole("group", { name: "Languages shown" });
    await user.click(within(chips).getByRole("button", { name: /^DE/ }));
    expect(screen.queryByText("Film.EN")).toBeNull();
    expect(screen.getByText("Film.DE")).toBeTruthy();
    await user.click(within(chips).getByRole("button", { name: /^DE/ }));
    expect(screen.getByText("Film.EN")).toBeTruthy();
  });
});

describe("Online subtitles: the file list (D215)", () => {
  const query = { title: "Film", sdId: null, tmdbId: null, imdbId: null, type: null, year: null, season: null, episode: null, languages: ["EN"] };
  const file = (name: string, missing: boolean) => ({
    path: `D:\\${name}.mkv`,
    name: `${name}.mkv`,
    label: "Movie",
    query,
    searchText: name,
    tmdbLabel: null,
    subtitleLanguages: missing ? [] : [{ code: "EN", name: "English", forced: false }],
    missing: missing ? [{ code: "EN", name: "English", onlyForced: false, sdh: false }] : [],
  });

  beforeEach(() => {
    vi.mocked(commands.subdlStatus).mockResolvedValue(ok({ state: "saved", note: null }));
    vi.mocked(commands.opensubtitlesStatus).mockResolvedValue(ok({ state: "saved", note: null }));
    vi.mocked(commands.subsourceStatus).mockResolvedValue(ok({ state: "saved", note: null }));
    vi.mocked(commands.jimakuStatus).mockResolvedValue(ok({ state: "saved", note: null }));
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ sources: ["subdl"], sendMoviehash: true }));
    vi.mocked(commands.subdlAccount).mockReturnValue(new Promise(() => {}));
    vi.mocked(commands.collapsedGroups).mockResolvedValue(ok([]));
    vi.mocked(commands.subdlFiles).mockResolvedValue(ok([file("Complete", false), file("Lacking", true)]));
  });

  it("lists every file, shows only what is missing, and “Only missing” hides the complete ones", async () => {
    const user = userEvent.setup();
    const library = ["Complete", "Lacking"].map(
      (name) =>
        ({ path: `D:\\${name}.mkv`, name: `${name}.mkv`, series: null, status: { status: "pending" } }) as unknown as LibraryFile_Serialize,
    );
    render(
      <OnlineSubtitlesTab
        active
        files={library}
        request={null}
        isLocked={() => false}
        onShowSeason={() => {}}
        onOpenSettings={vi.fn()}
        sevenZip
        onShowSevenZip={vi.fn()}
        back={null}
      />,
    );
    expect(await screen.findByText("Complete.mkv")).toBeTruthy();
    expect(screen.getByText("Lacking.mkv")).toBeTruthy();
    expect(screen.getByText("Missing: EN")).toBeTruthy();
    // The subtitles a file has are no badge in the row any more.
    expect(screen.queryByText("EN", { selector: "span" })).toBeNull();
    await user.click(screen.getByRole("button", { name: /^Only missing/ }));
    expect(screen.queryByText("Complete.mkv")).toBeNull();
    expect(screen.getByText("Lacking.mkv")).toBeTruthy();
    await user.click(screen.getByRole("button", { name: /^Show all/ }));
    expect(screen.getByText("Complete.mkv")).toBeTruthy();
  });
});
