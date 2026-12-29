// A backend for tests of the whole window: it answers the commands `App` sends at the start and
// keeps the file list, so a test can change it as the real one does, by an event.
import { emit } from "@tauri-apps/api/event";
import { mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import type {
  Appearance_Serialize,
  LibraryFile_Serialize,
  LibrarySnapshot_Serialize,
  RestoreNotice,
  ToolsStatus_Serialize,
} from "@/bindings";
import { EMPTY_WORK_VIEW } from "@/lib/work";

/** A listed file, not analysed yet; an episode when it is named like one (`Show S01E02.mkv`). */
export function listed(path: string, more: Partial<LibraryFile_Serialize> = {}): LibraryFile_Serialize {
  const name = path.split("/").pop() ?? path;
  const episode = /^(.*) S(\d+)E(\d+)/.exec(name);
  return {
    path,
    name,
    status: { status: "pending" },
    series:
      episode === null
        ? null
        : {
            name: episode[1] ?? "",
            key: (episode[1] ?? "").toLowerCase(),
            season: Number(episode[2]),
            episode: Number(episode[3]),
            lastEpisode: null,
          },
    originalLanguage: null,
    seriesLanguage: null,
    notice: null,
    remuxed: null,
    tmdb: null,
    seriesTmdb: null,
    title: { title: name.replace(/( S\d+E\d+)?\.mkv$/, ""), year: null },
    size: 1000,
    facts: { needsReview: false, tmdbUncertain: false, original: null, subtitles: [] },
    ...more,
  };
}

const APPEARANCE: Appearance_Serialize = {
  theme: "dark",
  scheme: "default",
  custom: { on: false, base: "default", font: "system", radius: "normal", pills: "round" },
  zoom: 100,
  removedTracks: "expanded",
  flagStyle: "letters",
  highlightLinks: true,
  animations: false,
  confirmRemoval: true,
};

const TOOLS = {
  packages: ["mkvToolNix", "ffmpeg", "mpv"].map((name) => ({
    package: name,
    displayName: name,
    ready: true,
    optional: false,
    programs: [],
    tools: [],
  })),
  sevenZip: null,
} as unknown as ToolsStatus_Serialize;

type Answers = Record<string, (args: Record<string, unknown>) => unknown>;

export type FakeBackend = {
  /** The commands sent, with their arguments, in order. */
  sent: { command: string; args: Record<string, unknown> }[];
  /** What a command was sent with, each time. */
  sentAs: (command: string) => Record<string, unknown>[];
  /** Replaces the list and tells the window, as after a change in the backend. */
  setFiles: (files: LibraryFile_Serialize[]) => Promise<void>;
};

/**
 * Starts the fake backend with `files` in the list. `answers` adds or replaces commands; one it
 * does not know is refused with an error, as the real backend refuses what it cannot do.
 */
export function fakeBackend(
  files: LibraryFile_Serialize[],
  {
    answers = {},
    appearance = {},
    restoreNotice = null,
  }: { answers?: Answers; appearance?: Partial<Appearance_Serialize>; restoreNotice?: RestoreNotice | null } = {},
): FakeBackend {
  let list = files;
  const snapshot = (): LibrarySnapshot_Serialize => ({
    files: list,
    warning: null,
    rulesNotice: null,
    newUnnamed: [],
    history: { undo: null, redo: null },
    addedSubtitles: [],
    looseSubtitles: [],
  });
  const setFiles = async (next: LibraryFile_Serialize[]) => {
    list = next;
    await emit("library-changed", snapshot());
  };
  const known: Answers = {
    library_snapshot: snapshot,
    work_view: () => EMPTY_WORK_VIEW,
    jobs_snapshot: () => [],
    appearance: () => ({ ...APPEARANCE, ...appearance }),
    tool_status: () => TOOLS,
    tmdb_status: () => ({ state: "keyring" }),
    restore_notice: () => restoreNotice,
    all_languages: () => [],
    servers: () => [],
    output_dir: () => null,
    collapsed_groups: () => [],
    file_list_width: () => 320,
    check_app_update: () => null,
    opensubtitles_quota: () => null,
    remove_files: () => 1,
    ...answers,
  };
  const sent: FakeBackend["sent"] = [];
  // jsdom lacks these; no test here depends on what they say.
  window.matchMedia = (query: string) => Object.assign(new EventTarget(), { matches: true, media: query }) as MediaQueryList;
  Element.prototype.scrollIntoView = () => {};
  window.ResizeObserver = class {
    observe() {}
    unobserve() {}
    disconnect() {}
  };
  mockWindows("main");
  mockIPC(
    (command, payload) => {
      const args = (payload ?? {}) as Record<string, unknown>;
      sent.push({ command, args });
      const answer = known[command];
      if (answer === undefined) throw { kind: "other", message: `The test does not answer ${command}` };
      return answer(args);
    },
    { shouldMockEvents: true },
  );
  return { sent, sentAs: (command) => sent.filter((s) => s.command === command).map((s) => s.args), setFiles };
}
