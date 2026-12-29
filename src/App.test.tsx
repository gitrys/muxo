import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { emit } from "@tauri-apps/api/event";
import { afterEach, describe, expect, it } from "vitest";
import type { AddPathsResult_Serialize, HistoryStepped, RestoreNotice } from "@/bindings";
import { fakeBackend, listed } from "@/test/fake-backend";
import { MOUSE_BACK, MOUSE_FORWARD } from "@/lib/mouse";
import { currentToasts, dismissToast } from "@/lib/toasts";
import App from "./App";

// What the window as a whole does: what it shows, where links lead and back, which dialogs ask.
// The parts themselves have their own tests.

const ALIEN = listed("/m/Alien.mkv");
const BRAZIL = listed("/m/Brazil.mkv");
const E1 = listed("/tv/Show S01E01.mkv");
const E2 = listed("/tv/Show S01E02.mkv");
const LIST = [ALIEN, BRAZIL, E1, E2];

type Setup = Parameters<typeof fakeBackend>[1];

async function open(files = LIST, setup: Setup = {}) {
  const backend = fakeBackend(files, setup);
  render(<App />);
  if (files.length > 0) await inList(files[0].name);
  // The rest of what the window reads at the start.
  await act(() => new Promise((done) => setTimeout(done)));
  return { ...backend, user: userEvent.setup() };
}

afterEach(() => currentToasts().forEach((toast) => dismissToast(toast.id)));

const list = () => screen.getByRole("complementary", { name: "File list" });
const inList = (name: string) => within(list()).findByText(name);
/** What stands beside the list: a file, a series, the tools, the settings. */
const main = () => within(screen.getByRole("main"));
const shownFile = (title: string) => main().findByRole("heading", { name: title });
const tab = (name: string) => screen.getByRole("tab", { name });
const currentTab = () => screen.getByRole("tab", { selected: true }).textContent;
/** In the part shown: the Subtitles tab, hidden beside it, has a way back too. */
const back = (name: string) =>
  waitFor(() => {
    const buttons = main().getAllByRole("button", { name: `Back to ${name}` });
    return buttons[buttons.length - 1];
  });
const mouse = (button: number) => fireEvent.mouseUp(document.body, { button });

/** The entry `item` of the right-click menu of a listed file. */
async function choose(user: ReturnType<typeof userEvent.setup>, name: string, item: string | RegExp) {
  fireEvent.contextMenu(await inList(name));
  await user.click(await screen.findByRole("menuitem", { name: item }));
}

const drop = (...paths: string[]) => act(() => emit("tauri://drag-drop", { paths, position: { x: 0, y: 0 } }));

const added = (firstAdded: string | null): AddPathsResult_Serialize => ({
  added: 1,
  alreadyListed: 0,
  skipped: [],
  excludedFiles: 0,
  excludedFolders: 0,
  firstAdded,
});

describe("what Main shows", () => {
  it("shows the file clicked, then the series clicked instead of it", async () => {
    const { user } = await open();
    expect(main().getByText("Select a file to see its tracks.")).toBeTruthy();
    await user.click(await inList("Alien.mkv"));
    await shownFile("Alien");
    await user.click(await inList("Show"));
    await shownFile("Show");
    expect(main().queryByRole("heading", { name: "Alien" })).toBeNull();
    await user.click(await inList("Brazil.mkv"));
    await shownFile("Brazil");
    expect(main().queryByRole("heading", { name: "Show" })).toBeNull();
  });

  it("shows several files together, also instead of a series", async () => {
    const { user } = await open();
    await user.click(await inList("Show"));
    await user.click(await inList("Alien.mkv"));
    await user.keyboard("{Control>}");
    await user.click(await inList("Brazil.mkv"));
    await user.keyboard("{/Control}");
    expect(await main().findByRole("heading", { name: "2 files selected" })).toBeTruthy();
  });

  it("forgets a file that left the list, also when it comes back (ta_01)", async () => {
    const { user, setFiles } = await open();
    await user.click(await inList("Alien.mkv"));
    await shownFile("Alien");
    await act(() => setFiles([BRAZIL]));
    expect(main().getByText("Select a file to see its tracks.")).toBeTruthy();
    await act(() => setFiles(LIST));
    expect(main().getByText("Select a file to see its tracks.")).toBeTruthy();
  });

  it("forgets a series whose last file left the list", async () => {
    const { user, setFiles } = await open();
    await user.click(await inList("Show"));
    await shownFile("Show");
    await act(() => setFiles([ALIEN]));
    expect(main().getByText("Select a file to see its tracks.")).toBeTruthy();
  });

  it("shows the first file added, unless one is shown already", async () => {
    const { user, setFiles } = await open([ALIEN], { answers: { add_paths: () => added(BRAZIL.path) } });
    await act(() => setFiles([ALIEN, BRAZIL]));
    await drop("/m");
    await shownFile("Brazil");
    await user.click(await inList("Alien.mkv"));
    await shownFile("Alien");
    await drop("/m");
    await waitFor(() => expect(currentToasts().some((t) => t.text === "Added 1 file.")).toBe(true));
    await shownFile("Alien");
  });

  it("shows the file an undo changed", async () => {
    const stepped: HistoryStepped = { label: "Name of track 1", paths: [BRAZIL.path], skipped: [] };
    const { user, sentAs } = await open(LIST, { answers: { undo_change: () => stepped } });
    await user.click(await inList("Alien.mkv"));
    await shownFile("Alien");
    fireEvent.keyDown(document.body, { key: "z", ctrlKey: true });
    await shownFile("Brazil");
    expect(sentAs("undo_change")).toHaveLength(1);
    // Only in Main: elsewhere the change would not be seen.
    await user.click(tab("Settings"));
    fireEvent.keyDown(document.body, { key: "z", ctrlKey: true });
    expect(sentAs("undo_change")).toHaveLength(1);
  });
});

describe("links and the way back (D80)", () => {
  const missing = {
    answers: {
      tool_status: () => ({
        packages: [
          { package: "mkvToolNix", displayName: "MKVToolNix", ready: false, optional: false, programs: [], hint: null },
        ],
        sevenZip: { displayName: "7-Zip", purpose: "", state: { kind: "missing" }, hint: null },
      }),
    },
  };

  it("leads to the tools and back to the file, by the button and by the mouse", async () => {
    const { user } = await open(LIST, missing);
    await user.click(await inList("Alien.mkv"));
    await user.click(await screen.findByRole("button", { name: "Show tools" }));
    await user.click(await back("Alien"));
    await shownFile("Alien");
    mouse(MOUSE_FORWARD);
    await back("Alien");
    mouse(MOUSE_BACK);
    await shownFile("Alien");
    // Nowhere further back: the file stays.
    mouse(MOUSE_BACK);
    await shownFile("Alien");
  });

  it("leads back to the series shown", async () => {
    const { user } = await open(LIST, missing);
    await user.click(await inList("Show"));
    await user.click(await screen.findByRole("button", { name: "Show tools" }));
    await user.click(await back("Show"));
    await shownFile("Show");
  });

  it("offers no way back after a tab was chosen by hand", async () => {
    const { user } = await open(LIST, missing);
    await user.click(await inList("Alien.mkv"));
    await user.click(await screen.findByRole("button", { name: "Show tools" }));
    await back("Alien");
    await user.click(tab("Settings"));
    expect(screen.queryByRole("button", { name: /^Back to/ })).toBeNull();
    mouse(MOUSE_BACK);
    expect(currentTab()).toContain("Settings");
  });

  it("opens the original language's dialog again on the way back from its settings", async () => {
    const { user } = await open(LIST, { answers: { tmdb_status: () => ({ state: "none" }) } });
    await choose(user, "Alien.mkv", /Original language/);
    const dialog = await screen.findByRole("dialog");
    await user.click(within(dialog).getByRole("button", { name: "Add a key" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(currentTab()).toContain("Settings");
    mouse(MOUSE_BACK);
    expect(await screen.findByRole("dialog")).toBeTruthy();
    await user.keyboard("{Escape}");
    expect(currentTab()).toBe("Main");
  });

  it("leads from the file list's menu to Online subtitles and back", async () => {
    const { user } = await open();
    await choose(user, "Alien.mkv", /online/i);
    expect(currentTab()).toBe("Online subtitles");
    mouse(MOUSE_BACK);
    expect(currentTab()).toBe("Main");
  });
});

describe("the activity center (D193)", () => {
  it("shows a file it names in Main, and closes for it", async () => {
    const facts = {
      needsReview: true,
      tmdbUncertain: true,
      original: { code: "en", reason: "TMDB, uncertain match: Brazil (1985)", uncertain: true },
      subtitles: [],
    };
    const { user } = await open([ALIEN, { ...BRAZIL, facts }]);
    await user.click(tab("Subtitles"));
    await user.click(screen.getByRole("button", { name: /^Activity: .*1 need/ }));
    const center = await screen.findByRole("region", { name: "Activity" });
    await user.click(within(center).getByRole("button", { name: /^Show in Main/ }));
    expect(screen.queryByRole("region", { name: "Activity" })).toBeNull();
    expect(currentTab()).toBe("Main");
    await shownFile("Brazil");
    mouse(MOUSE_BACK);
    expect(currentTab()).toBe("Subtitles");
  });
});

describe("what asks first", () => {
  it("removes files after the question, or at once when it is off (D118)", async () => {
    const asked = await open();
    await choose(asked.user, "Alien.mkv", /^Remove/);
    const dialog = await screen.findByRole("dialog");
    expect(asked.sentAs("remove_files")).toEqual([]);
    await asked.user.click(within(dialog).getByRole("button", { name: /^Remove/ }));
    expect(asked.sentAs("remove_files")).toEqual([{ paths: [ALIEN.path] }]);
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("removes files at once when the question is off (D118)", async () => {
    const { user, sentAs } = await open(LIST, { appearance: { confirmRemoval: false } });
    await choose(user, "Alien.mkv", /^Remove/);
    await waitFor(() => expect(sentAs("remove_files")).toEqual([{ paths: [ALIEN.path] }]));
    expect(screen.queryByRole("dialog")).toBeNull();
  });
});

describe("files dropped on the window", () => {
  it("fill Audio sync while it shows, not the list (D142)", async () => {
    const { user, sentAs } = await open(LIST, { answers: { pair_audio_files: () => [] } });
    await user.click(tab("Audio sync"));
    await drop("/m/a.mkv");
    await waitFor(() => expect(sentAs("pair_audio_files")).toEqual([{ references: ["/m/a.mkv"], others: [] }]));
    expect(sentAs("add_paths")).toEqual([]);
  });

  it("are assigned to videos on the Subtitles tab (D74)", async () => {
    const { user, sentAs } = await open(LIST, {
      answers: { subtitle_files: () => ({ files: ["/s/Alien.srt"], skipped: 0 }) },
    });
    await user.click(tab("Subtitles"));
    await drop("/s");
    expect(within(await screen.findByRole("dialog")).getAllByText(/Alien\.srt/).length).toBeGreaterThan(0);
    expect(sentAs("add_paths")).toEqual([]);
  });

  it("go into the list from every other tab, which Main then shows", async () => {
    const { user, sentAs } = await open(LIST, { answers: { add_paths: () => added(null) } });
    await user.click(tab("Settings"));
    await drop("/m/New.mkv");
    expect(sentAs("add_paths")).toEqual([{ paths: ["/m/New.mkv"] }]);
    expect(currentTab()).toBe("Main");
  });
});

describe("after a restore (D192)", () => {
  const notice: RestoreNotice = { failed: null, gaps: [{ kind: "tmdbKey" }], keysWaiting: false, listRestored: false };

  it("leads to what to set up and asks again at the next start", async () => {
    const { user, sentAs } = await open([], { restoreNotice: notice });
    await user.click(await screen.findByRole("button", { name: "Open TMDB" }));
    expect(currentTab()).toContain("Settings");
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(sentAs("dismiss_restore_notice")).toEqual([]);
  });

  it("is done once closed", async () => {
    const { user, sentAs } = await open([], { restoreNotice: notice, answers: { dismiss_restore_notice: () => null } });
    const dialog = await screen.findByRole("dialog");
    await user.click(within(dialog).getAllByRole("button", { name: "Close" })[0]);
    expect(sentAs("dismiss_restore_notice")).toHaveLength(1);
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("only says so when nothing is left to set up", async () => {
    await open([], { restoreNotice: { ...notice, gaps: [] } });
    await waitFor(() =>
      expect(currentToasts().map((t) => t.text)).toContain(
        "Database restored from the backup; nothing is left to set up.",
      ),
    );
    expect(screen.queryByRole("dialog")).toBeNull();
  });
});
