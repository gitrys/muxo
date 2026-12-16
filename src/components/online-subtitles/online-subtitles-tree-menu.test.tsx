import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { commands, type GroupList, type LibraryFile_Serialize, type SubdlFile_Serialize } from "@/bindings";
import { OnlineSubtitlesTab } from "./online-subtitles-tab";

// The collapsed sections live in the backend (D160): what the list saves, it reads on its next start.
const { store } = vi.hoisted(() => ({ store: { collapsed: [] as string[] } }));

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
      subdlFiles: vi.fn(),
      subdlAccount: vi.fn(),
      collapsedGroups: vi.fn(() => Promise.resolve({ status: "ok", data: [...store.collapsed] })),
      setCollapsedGroups: vi.fn((_list: GroupList, ids: string[]) => {
        store.collapsed = [...ids];
        return Promise.resolve({ status: "ok", data: [...ids] });
      }),
    },
  };
});

const ok = <T,>(data: T) => ({ status: "ok" as const, data });

const HOME = "Home for Christmas";
const HOME_SEASONS = ["season:home for christmas:1", "season:home for christmas:2"];

function episode(show: string, season: number, number: number): LibraryFile_Serialize {
  const code = `S${String(season).padStart(2, "0")}E${String(number).padStart(2, "0")}`;
  const name = `${show} ${code}.mkv`;
  return {
    path: `D:\\${name}`,
    name,
    size: null,
    status: { status: "pending" },
    series: { name: show, key: show.toLowerCase(), season, episode: number, lastEpisode: null },
    facts: { needsReview: false, tmdbUncertain: false },
  } as unknown as LibraryFile_Serialize;
}

const movie = (name: string) =>
  ({
    path: `D:\\${name}`,
    name,
    size: null,
    status: { status: "pending" },
    series: null,
    facts: { needsReview: false, tmdbUncertain: false },
  }) as unknown as LibraryFile_Serialize;

/** Home for Christmas with two seasons and a movie. */
const FILES = [episode(HOME, 1, 1), episode(HOME, 1, 2), episode(HOME, 2, 1), movie("Heat.mkv")];

/** The tab's own entry for a file of the list. */
const listed = (file: LibraryFile_Serialize): SubdlFile_Serialize =>
  ({
    path: file.path,
    name: file.name,
    label: file.name,
    query: { title: file.name, sdId: null, tmdbId: null, imdbId: null, type: null, year: null, season: null, episode: null, languages: [] },
    searchText: file.name,
    tmdbLabel: null,
    subtitleLanguages: [],
    missing: [],
  }) as SubdlFile_Serialize;

async function renderTab(collapsed: string[]) {
  store.collapsed = collapsed;
  render(
    <OnlineSubtitlesTab
      active
      files={FILES}
      request={null}
      isLocked={() => false}
      onShowSeason={() => {}}
      onOpenSettings={() => {}}
      sevenZip
      onShowSevenZip={() => {}}
      back={null}
    />,
  );
  await screen.findByRole("region", { name: HOME });
}

/** "open" or "closed" for the series, then each shown season with its state and shown episodes. */
function shown(): string[] {
  const region = screen.getByRole("region", { name: HOME });
  const own = within(region).getAllByRole("button")[0];
  const seasons = within(region)
    .queryAllByRole("group")
    .map((group) => {
      const chevron = within(group).getByRole("button", { name: /^(Collapse|Expand) Season/ });
      const label = /Season \d+/.exec(chevron.getAttribute("aria-label") ?? "")?.[0];
      const episodes = within(group).queryAllByTitle(/\.mkv$/).length;
      return `${label} ${chevron.getAttribute("aria-expanded") === "true" ? "open" : "closed"} ${episodes}`;
    });
  return [own.getAttribute("aria-expanded") === "true" ? "open" : "closed", ...seasons];
}

const ALL_CLOSED = ["open", "Season 01 closed 0", "Season 02 closed 0"];
const ALL_OPEN = ["open", "Season 01 open 2", "Season 02 open 1"];

const seriesHeading = () => within(screen.getByRole("region", { name: HOME })).getAllByRole("button")[0];
const seasonHeading = (season: string) =>
  within(screen.getByRole("group", { name: `${HOME}, ${season}` })).getByTitle(
    `Search subtitles for all episodes of ${HOME}, ${season}`,
  );

async function rightClick(target: HTMLElement) {
  fireEvent.contextMenu(target);
  return screen.findByRole("menu");
}

function entries(menu: HTMLElement): string[] {
  return within(menu)
    .getAllByRole("menuitem")
    .map((item) => `${item.textContent}${item.getAttribute("aria-disabled") === "true" ? " (off)" : ""}`);
}

const savedLast = () => [...(vi.mocked(commands.setCollapsedGroups).mock.lastCall?.[1] ?? [])].sort();

describe("Expand all / Collapse all in the Online subtitles list", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    vi.mocked(commands.subdlStatus).mockResolvedValue(ok({ state: "saved", note: null }));
    vi.mocked(commands.opensubtitlesStatus).mockResolvedValue(ok({ state: "saved", note: null }));
    vi.mocked(commands.subsourceStatus).mockResolvedValue(ok({ state: "saved", note: null }));
    vi.mocked(commands.jimakuStatus).mockResolvedValue(ok({ state: "saved", note: null }));
    vi.mocked(commands.onlineSubtitlesSettings).mockResolvedValue(ok({ sources: ["subdl"], sendMoviehash: true }));
    vi.mocked(commands.subdlFiles).mockResolvedValue(ok(FILES.map(listed)));
    vi.mocked(commands.subdlAccount).mockReturnValue(new Promise(() => {}));
  });

  it("opens and closes all seasons of a series from its heading, an entry off when it would change nothing", async () => {
    const user = userEvent.setup();
    await renderTab([...HOME_SEASONS]);
    expect(shown()).toEqual(ALL_CLOSED);

    let menu = await rightClick(seriesHeading());
    expect(entries(menu)).toEqual(["Expand all", "Collapse all (off)"]);
    await user.click(within(menu).getByRole("menuitem", { name: "Expand all" }));
    expect(shown()).toEqual(ALL_OPEN);
    await waitFor(() => expect(savedLast()).toEqual([]));

    menu = await rightClick(seriesHeading());
    expect(entries(menu)).toEqual(["Expand all (off)", "Collapse all"]);
    await user.click(within(menu).getByRole("menuitem", { name: "Collapse all" }));
    expect(shown()).toEqual(ALL_CLOSED);
    await waitFor(() => expect(savedLast()).toEqual(HOME_SEASONS));
  });

  it("acts on the whole series from a season heading", async () => {
    const user = userEvent.setup();
    await renderTab([HOME_SEASONS[0]]);
    expect(shown()).toEqual(["open", "Season 01 closed 0", "Season 02 open 1"]);

    let menu = await rightClick(seasonHeading("Season 02"));
    expect(entries(menu)).toEqual(["Expand all", "Collapse all"]);
    await user.click(within(menu).getByRole("menuitem", { name: "Expand all" }));
    expect(shown()).toEqual(ALL_OPEN);

    menu = await rightClick(seasonHeading("Season 01"));
    await user.click(within(menu).getByRole("menuitem", { name: "Collapse all" }));
    expect(shown()).toEqual(ALL_CLOSED);
  });

  it("opens no menu on the Movies heading or on a file", async () => {
    await renderTab([]);
    fireEvent.contextMenu(screen.getByRole("button", { name: /^Movies/ }));
    fireEvent.contextMenu(screen.getByTitle("D:\\Heat.mkv"));
    fireEvent.contextMenu(screen.getByTitle(`D:\\${HOME} S01E01.mkv`));
    expect(screen.queryByRole("menu")).toBeNull();
  });
});
