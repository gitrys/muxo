import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { commands, type FileActions_Serialize, type GroupList, type LibraryFile_Serialize } from "@/bindings";
import type { FileMenuActions } from "@/components/file-list-menu";
import type { Work } from "@/lib/work";
import { FileList } from "./file-list";

// The collapsed sections live in the backend (D160): what the list saves, it reads on its next start.
const { store } = vi.hoisted(() => ({ store: { collapsed: [] as string[] } }));

vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  return {
    ...actual,
    commands: {
      ...actual.commands,
      collapsedGroups: vi.fn(() => Promise.resolve({ status: "ok", data: [...store.collapsed] })),
      setCollapsedGroups: vi.fn((_list: GroupList, ids: string[]) => {
        store.collapsed = [...ids];
        return Promise.resolve({ status: "ok", data: [...ids] });
      }),
    },
  };
});

const HOME = "Home for Christmas";
const HOME_SEASONS = ["season:home for christmas:1", "season:home for christmas:2", "season:home for christmas:3"];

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

/** Home for Christmas with three seasons, Dark with one, and two movies. */
const FILES = [
  episode(HOME, 1, 1),
  episode(HOME, 1, 2),
  episode(HOME, 2, 1),
  episode(HOME, 3, 1),
  episode(HOME, 3, 2),
  episode("Dark", 1, 1),
  movie("Heat.mkv"),
  movie("Ronin.mkv"),
];

const work: Work = {
  view: undefined as never,
  of: () => undefined,
  actions: () => ({ remux: true, reanalyse: true, revert: true, addSubtitle: true, reveal: true }) as unknown as FileActions_Serialize,
  locked: () => false,
  quickEditable: () => false,
};

const actions: FileMenuActions = {
  remux: vi.fn(),
  quickEdit: vi.fn(),
  reanalyze: vi.fn(),
  revert: vi.fn(),
  remove: vi.fn(),
  originalLanguage: vi.fn(),
  confirmTmdb: vi.fn(),
  reveal: vi.fn(),
  addSubtitle: vi.fn(),
  searchOnline: vi.fn(),
  addSubtitlesToSeason: vi.fn(),
  searchSeasonOnline: vi.fn(),
};

/** Starts with every season of Home for Christmas and Dark's season collapsed, waiting for the saved state. */
async function renderList(collapsed = [...HOME_SEASONS, "season:dark:1"]) {
  store.collapsed = collapsed;
  render(
    <FileList
      files={FILES}
      current={null}
      selection={{ ids: new Set(), anchor: null }}
      onChange={vi.fn()}
      onRemove={vi.fn()}
      confirmRemoval={false}
      analysing={false}
      work={work}
      showDone
      onToggleShowDone={vi.fn()}
      onClearDone={vi.fn()}
      filter="all"
      onFilter={vi.fn()}
      onAddFiles={vi.fn()}
      onAddFolder={vi.fn()}
      onDrop={vi.fn()}
      menu={actions}
      selectedGroup={null}
      onSelectGroup={vi.fn()}
    />,
  );
  await screen.findByRole("region", { name: HOME });
}

/**
 * A section as the list shows it: "open" or "closed", then each shown season with its state and
 * the number of its shown episodes, e.g. ["open", "Season 01 closed 0", "Season 02 open 1"].
 */
function shown(show: string): string[] {
  const region = screen.getByRole("region", { name: show });
  const own = within(region).getByRole("button", { name: new RegExp(`^(Collapse|Expand) ${show}$`) });
  const seasons = within(region)
    .queryAllByRole("group")
    .map((group) => {
      const chevron = within(group).getByRole("button", { name: /^(Collapse|Expand) Season/ });
      const label = /Season \d+/.exec(chevron.getAttribute("aria-label") ?? "")?.[0];
      const episodes = within(group).queryAllByRole("button", { name: /^S\d\dE\d\d/ }).length;
      return `${label} ${chevron.getAttribute("aria-expanded") === "true" ? "open" : "closed"} ${episodes}`;
    });
  return [own.getAttribute("aria-expanded") === "true" ? "open" : "closed", ...seasons];
}

const ALL_CLOSED = ["open", "Season 01 closed 0", "Season 02 closed 0", "Season 03 closed 0"];
const ALL_OPEN = ["open", "Season 01 open 2", "Season 02 open 1", "Season 03 open 2"];

/** Right-clicks `target` and returns the menu that opens. */
async function rightClick(target: HTMLElement) {
  fireEvent.contextMenu(target);
  return screen.findByRole("menu");
}

/** The menu's entries in order, "(off)" after one that cannot be chosen. */
function entries(menu: HTMLElement): string[] {
  return within(menu)
    .getAllByRole("menuitem")
    .map((item) => `${item.textContent}${item.getAttribute("aria-disabled") === "true" ? " (off)" : ""}`);
}

/** The part of a heading beside its chevron (it shows the episodes on the right, D126). */
const seriesHeading = (show: string) =>
  within(screen.getByRole("region", { name: show })).getByTitle(`Show all episodes of ${show}`);
const seasonHeading = (show: string, season: string) =>
  within(screen.getByRole("group", { name: `${show}, ${season}` })).getByTitle(`Show all episodes of ${season}`);

/** What the list saved last, sorted (D160). */
const savedLast = () => [...(vi.mocked(commands.setCollapsedGroups).mock.lastCall?.[1] ?? [])].sort();

beforeEach(() => {
  vi.clearAllMocks();
});

describe("Expand all / Collapse all in the file list menu", () => {
  it("offers both on a series heading, off when there is nothing to do, and opens or closes all its seasons", async () => {
    const user = userEvent.setup();
    await renderList();
    expect(shown(HOME)).toEqual(ALL_CLOSED);

    let menu = await rightClick(seriesHeading(HOME));
    expect(entries(menu).slice(0, 2)).toEqual(["Expand all", "Collapse all (off)"]);
    // A line parts them from the file entries.
    expect(menu.children[2].getAttribute("role")).toBe("separator");
    await user.click(within(menu).getByRole("menuitem", { name: "Expand all" }));

    expect(shown(HOME)).toEqual(ALL_OPEN);
    expect(savedLast()).toEqual(["season:dark:1"]);

    menu = await rightClick(seriesHeading(HOME));
    expect(entries(menu).slice(0, 2)).toEqual(["Expand all (off)", "Collapse all"]);
    await user.click(within(menu).getByRole("menuitem", { name: "Collapse all" }));

    expect(shown(HOME)).toEqual(ALL_CLOSED);
    expect(savedLast()).toEqual([...HOME_SEASONS, "season:dark:1"].sort());
  });

  it("acts on all seasons of the series from a season heading, above the season entries", async () => {
    const user = userEvent.setup();
    await renderList();

    let menu = await rightClick(seasonHeading(HOME, "Season 02"));
    expect(entries(menu).slice(0, 4)).toEqual([
      "Expand all",
      "Collapse all (off)",
      "Add subtitles to episodes…",
      "Search subtitles online for this season",
    ]);
    await user.click(within(menu).getByRole("menuitem", { name: "Expand all" }));
    expect(shown(HOME)).toEqual(ALL_OPEN);

    menu = await rightClick(seasonHeading(HOME, "Season 03"));
    await user.click(within(menu).getByRole("menuitem", { name: "Collapse all" }));
    expect(shown(HOME)).toEqual(ALL_CLOSED);
  });

  it("opens a collapsed series with its seasons, or with its seasons collapsed", async () => {
    const user = userEvent.setup();
    await renderList();
    const collapseSeries = () => user.click(screen.getByRole("button", { name: `Collapse ${HOME}` }));

    // Seasons collapsed too: "Collapse all" still has the series to open.
    await collapseSeries();
    expect(shown(HOME)).toEqual(["closed"]);
    let menu = await rightClick(seriesHeading(HOME));
    expect(entries(menu).slice(0, 2)).toEqual(["Expand all", "Collapse all"]);
    await user.click(within(menu).getByRole("menuitem", { name: "Collapse all" }));
    expect(shown(HOME)).toEqual(ALL_CLOSED);

    await collapseSeries();
    menu = await rightClick(seriesHeading(HOME));
    await user.click(within(menu).getByRole("menuitem", { name: "Expand all" }));
    expect(shown(HOME)).toEqual(ALL_OPEN);

    // Seasons open: "Expand all" still has the series to open.
    await collapseSeries();
    menu = await rightClick(seriesHeading(HOME));
    expect(entries(menu).slice(0, 2)).toEqual(["Expand all", "Collapse all"]);
    await user.click(within(menu).getByRole("menuitem", { name: "Expand all" }));
    expect(shown(HOME)).toEqual(ALL_OPEN);
  });

  it("leaves other series and the movies as they were", async () => {
    const user = userEvent.setup();
    await renderList();
    const dark = shown("Dark");
    expect(dark).toEqual(["open", "Season 01 closed 0"]);

    const menu = await rightClick(seriesHeading(HOME));
    await user.click(within(menu).getByRole("menuitem", { name: "Expand all" }));

    expect(shown("Dark")).toEqual(dark);
    const movies = screen.getByRole("region", { name: "Movies" });
    expect(within(movies).getByRole("button", { name: /^Movies/ }).getAttribute("aria-expanded")).toBe("true");
    expect(within(movies).getByRole("button", { name: /^Heat\.mkv/ })).toBeTruthy();
  });

  it("is not offered on a file or on Movies, also right after a series heading", async () => {
    await renderList([]);
    const close = async (menu: HTMLElement) => {
      fireEvent.keyDown(menu, { key: "Escape" });
      await waitFor(() => expect(menu.isConnected).toBe(false));
    };

    let menu = await rightClick(seriesHeading(HOME));
    expect(entries(menu)[0]).toBe("Expand all (off)");
    await close(menu);

    menu = await rightClick(screen.getByTitle(episode(HOME, 1, 1).path));
    expect(entries(menu)[0]).toBe("Add subtitle…");
    expect(entries(menu).join()).not.toMatch(/Expand all|Collapse all/);
    await close(menu);

    menu = await rightClick(screen.getByRole("button", { name: /^Movies/ }));
    expect(entries(menu)[0]).toBe("Original language… (2)");
    expect(entries(menu).join()).not.toMatch(/Expand all|Collapse all/);
  });

  it("works by keyboard from the heading's ⋯: Enter opens, arrow keys move, Enter chooses", async () => {
    const user = userEvent.setup();
    await renderList();

    const more = screen.getByRole("button", { name: `More for ${HOME}` });
    more.focus();
    await user.keyboard("{Enter}");
    let menu = await screen.findByRole("menu");
    expect(entries(menu).slice(0, 2)).toEqual(["Expand all", "Collapse all (off)"]);
    expect(document.activeElement?.textContent).toBe("Expand all");
    await user.keyboard("{Enter}");
    expect(shown(HOME)).toEqual(ALL_OPEN);

    more.focus();
    await user.keyboard("{Enter}");
    menu = await screen.findByRole("menu");
    // "Expand all" is off: the focus starts on "Collapse all" and the arrows skip the one that is off.
    expect(document.activeElement?.textContent).toBe("Collapse all");
    await user.keyboard("{ArrowDown}{ArrowUp}{ArrowUp}");
    expect(document.activeElement?.textContent).toBe("Collapse all");
    await user.keyboard("{Enter}");
    expect(shown(HOME)).toEqual(ALL_CLOSED);
    expect(menu.isConnected).toBe(false);
  });
});
