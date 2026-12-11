import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import {
  commands,
  type CueRow,
  type LibraryFile_Serialize,
  type LooseRow_Serialize,
  type SubtitleCheck_Serialize,
  type Track_Serialize,
} from "@/bindings";
import { useSubtitleBatch } from "@/hooks/use-subtitle-batch";
import { NO_VIDEO_SYNC } from "@/lib/subtitle-batch";
import { type SubtitlesViewActions, SubtitlesView } from "./subtitles-view";

// The tab's settings and panels stand still here: only the list, its menus and the editor count.
vi.mock("@/components/subtitles/subtitle-tools", () => ({
  useSubtitleTools: () => ({ tools: { open: false, tab: "hi", manualMode: "shift" }, error: null, set: () => {} }),
  useHiRuleCount: () => ({ count: null, error: null }),
  SubtitleToolsChips: () => null,
  SubtitleToolsPanel: () => null,
}));
vi.mock("@/components/settings/sync-settings", () => {
  const value = { value: null, error: null, reload: () => {}, save: () => Promise.resolve() };
  return { useSyncSettings: () => ({ settings: value, engineList: value }) };
});
vi.mock("@/hooks/use-subtitle-files", () => ({
  useSubtitleFiles: () => ({ rules: null, error: null, reload: () => {} }),
}));
vi.mock("@/hooks/use-collapsed-groups", () => {
  const none = new Set<string>();
  return { useCollapsedGroups: () => ({ collapsed: none, ready: true, set: () => {} }) };
});
const { CUES } = vi.hoisted(() => ({
  CUES: [{ index: 1, start: "00:00:01,000", startMs: 1000, endMs: 2000, text: "[Door creaks] Hello." }] as CueRow[],
}));
vi.mock("@/hooks/use-cues", () => ({
  cueCache: { keep: () => {}, prefetch: () => () => {} },
  useCues: () => ({ cues: CUES, error: null, unavailable: null }),
}));
vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  return {
    ...actual,
    commands: {
      ...actual.commands,
      hiChangeCounts: vi.fn((items: unknown[]) => Promise.resolve({ status: "ok" as const, data: items.map(() => 0) })),
      processSubtitles: vi.fn(() => Promise.resolve({ status: "ok" as const, data: [] })),
      playSubtitleAt: vi.fn(() => Promise.resolve({ status: "ok" as const, data: null })),
    },
  };
});

const LOOSE_ID = 1000;
const flags = { default: false, forced: false, enabled: true, hearingImpaired: false, visualImpaired: false, commentary: false, original: false };
function subtitleTrack(id: number, fileName: string): Track_Serialize {
  return {
    id,
    kind: "subtitles",
    codec: "SubRip/SRT",
    language: "en",
    languageIetf: null,
    name: null,
    channels: null,
    flags,
    cues: 12,
    cuesEstimated: false,
    number: null,
    external: { path: `C:\\Muxo\\copies\\${fileName}`, fileName, sourceId: 0, charset: null, missing: false },
    frameDurationNs: null,
    audioProfile: null,
  };
}
function check(track: number, restoreBlocked: string | null = null): SubtitleCheck_Serialize {
  return { track, srt: true, processBlocked: null, saveBlocked: null, cuesBlocked: null, restoreBlocked, syncAudio: 1 };
}
function loose(path: string, fileName: string, savedTo: string | null): LooseRow_Serialize {
  return { path, track: subtitleTrack(LOOSE_ID, fileName), check: check(LOOSE_ID), savedTo };
}

const FILM = "D:\\Films\\Film.mkv";
// A film with one audio track and one added subtitle; only what the tab reads of it.
const film = {
  path: FILM,
  name: "Film.mkv",
  series: null,
  status: {
    status: "ready",
    tracks: [{ ...subtitleTrack(1, "x"), kind: "audio", external: null }, subtitleTrack(3, "Film.en.srt")],
    proposal: { tracks: [{ id: 1, keep: true, language: { value: "en" }, codec: "AAC", channels: "2.0" }] },
  },
  facts: { subtitles: [check(3)] },
} as unknown as LibraryFile_Serialize;
const files = [film];
const NOISE = "D:\\Subs\\Noise.srt";
const looseRows = [loose(NOISE, "Noise.srt", "D:\\Subs\\Noise.no-hi.srt"), loose("D:\\Subs\\Plain.srt", "Plain.srt", null)];

function actionSpies(): SubtitlesViewActions {
  return {
    assign: vi.fn(),
    play: vi.fn(),
    showInMain: vi.fn(),
    openWorkingFolder: vi.fn(),
    remove: vi.fn(),
    revealSaved: vi.fn(),
    restore: vi.fn(),
    retry: vi.fn(),
    openSettings: vi.fn(),
    openHiRules: vi.fn(),
    showMpv: vi.fn(),
    showTool: vi.fn(),
  };
}

/** The tab as the window shows it, with its real batch state. */
function Tab({ actions }: { actions: SubtitlesViewActions }) {
  const batch = useSubtitleBatch();
  return (
    <SubtitlesView
      active
      files={files}
      loose={looseRows}
      jobs={[]}
      batch={batch}
      isLocked={() => false}
      playBlocked={null}
      confirmRemoval
      error={null}
      back={null}
      actions={actions}
    />
  );
}

function renderTab() {
  const actions = actionSpies();
  render(<Tab actions={actions} />);
  return { actions, user: userEvent.setup() };
}

const rowOf = (fileName: string) => {
  const row = screen.getByText(fileName, { selector: "span" }).closest("tr");
  if (row === null) throw new Error(`No row for ${fileName}`);
  return row;
};
const box = (name: string) => screen.getByRole<HTMLInputElement>("checkbox", { name });
const menuItems = () => screen.getAllByRole("menuitem").map((item) => item.textContent);

beforeEach(() => {
  vi.mocked(commands.processSubtitles).mockClear();
  vi.mocked(commands.playSubtitleAt).mockClear();
});

describe("SubtitlesView: subtitles without a video (D116)", () => {
  it("lists them after the videos' rows, as “No video” without an audio track", () => {
    renderTab();
    const order = ["Movies", "Film.en.srt", "Without a video", "Noise.srt", "Plain.srt"];
    const rows = within(screen.getByRole("table")).getAllByRole("row");
    const at = order.map((text) => rows.findIndex((row) => row.textContent?.includes(text)));
    expect(at.every((index, i) => index >= 0 && (i === 0 || index > (at[i - 1] ?? -1)))).toBe(true);

    const noise = within(rowOf("Noise.srt"));
    expect(noise.getByText("No video").getAttribute("title")).toBe(
      "Not added to a video: Process removes its HI and saves it next to the file as name.no-hi.srt\nLast saved: D:\\Subs\\Noise.no-hi.srt",
    );
    expect(noise.getByTitle("No video").textContent).toBe("—");
    expect(noise.queryByRole("combobox")).toBeNull();
    expect(within(rowOf("Film.en.srt")).getByRole("combobox", { name: "Audio track for Film.en.srt" })).toBeTruthy();
  });

  it("keeps them out of Sync and “Sync all”, not out of Remove HI", async () => {
    const { user } = renderTab();
    expect(box("Sync Noise.srt").disabled).toBe(true);
    expect(box("Sync Noise.srt").title).toBe(NO_VIDEO_SYNC);
    expect(box("Sync Film.en.srt").disabled).toBe(false);

    await user.click(box("Sync all"));
    expect(box("Sync Film.en.srt").checked).toBe(true);
    expect(box("Sync Noise.srt").checked).toBe(false);
    expect(box("Sync Plain.srt").checked).toBe(false);

    await user.click(box("Remove HI for all"));
    for (const name of ["Film.en.srt", "Noise.srt", "Plain.srt"]) expect(box(`Remove HI from ${name}`).checked).toBe(true);
  });

  it("processes one with Remove HI only", async () => {
    const { user } = renderTab();
    await user.click(box("Remove HI from Noise.srt"));
    await user.click(within(rowOf("Noise.srt")).getByRole("button", { name: "Process" }));
    expect(vi.mocked(commands.processSubtitles).mock.lastCall?.[0]).toEqual([
      { path: NOISE, trackId: LOOSE_ID, removeHi: true, sync: null },
    ]);
  });

  it("offers neither Play nor Show in Main, but the saved file, and timing blocked with its reason", async () => {
    const { actions, user } = renderTab();
    await user.click(screen.getByRole("button", { name: "More for Noise.srt" }));
    expect(menuItems()).toEqual([
      "Show saved file",
      "Preview HI removal…",
      "Rules for “without HI”…",
      "Restore original",
      "Adjust timing…: Timing needs a video to check the lines against; add the subtitle to a video for that.",
      "Open working folder",
      "Remove from the list…",
    ]);
    expect(screen.getByRole("menuitem", { name: /^Adjust timing…/ }).getAttribute("aria-disabled")).toBe("true");

    await user.click(screen.getByRole("menuitem", { name: "Show saved file" }));
    expect(actions.revealSaved).toHaveBeenCalledWith(NOISE);
    await user.click(screen.getByRole("button", { name: "More for Noise.srt" }));
    await user.click(screen.getByRole("menuitem", { name: "Open working folder" }));
    expect(actions.openWorkingFolder).toHaveBeenCalledWith(NOISE);
  });

  it("has no “Show saved file” before anything was saved", async () => {
    const { user } = renderTab();
    await user.click(screen.getByRole("button", { name: "More for Plain.srt" }));
    expect(menuItems()).not.toContain("Show saved file");
  });

  it("asks before one leaves the list, and removes it only on confirming", async () => {
    const { actions, user } = renderTab();
    await user.click(screen.getByRole("button", { name: "More for Noise.srt" }));
    await user.click(screen.getByRole("menuitem", { name: "Remove from the list…" }));

    const question = screen.getByRole("dialog", { name: "Remove Noise.srt?" });
    expect(question.textContent).toContain("your own file and a result saved next to it stay as they are");
    await user.click(within(question).getByRole("button", { name: "Cancel" }));
    expect(actions.remove).not.toHaveBeenCalled();

    await user.click(screen.getByRole("button", { name: "More for Noise.srt" }));
    await user.click(screen.getByRole("menuitem", { name: "Remove from the list…" }));
    await user.click(screen.getByRole("button", { name: "Remove" }));
    expect(actions.remove).toHaveBeenCalledWith([
      { path: NOISE, trackId: LOOSE_ID, name: "Noise.srt", withoutVideo: true },
    ]);
  });

  it("keeps Play and Show in Main for a subtitle of a video beside them", async () => {
    const { actions, user } = renderTab();
    await user.click(screen.getByRole("button", { name: "More for Film.en.srt" }));
    const items = menuItems();
    expect(items).toContain("Play in mpv");
    expect(items).toContain("Show in Main");
    expect(items).toContain("Adjust timing…");
    expect(items).toContain("Remove from the video…");
    expect(items).not.toContain("Show saved file");
    await user.click(screen.getByRole("menuitem", { name: "Play in mpv" }));
    expect(actions.play).toHaveBeenCalledWith(FILM, 3, 1);
  });

  it("opens the editor without a video: no audio, timing explained, cues play nothing", async () => {
    const { user } = renderTab();
    await user.dblClick(within(rowOf("Noise.srt")).getByText("No video"));

    const editor = within(screen.getByRole("region", { name: "Editing Noise.srt" }));
    expect(editor.getByText(/^without a video/)).toBeTruthy();
    expect(editor.getByTitle("No video").textContent).toBe("—");
    expect(editor.getByRole("tabpanel").textContent).toBe(
      "Timing needs a video to check the lines against; add the subtitle to a video for that.",
    );

    // The cue list says why it cannot play, and a double-click on a cue plays nothing.
    expect(editor.getByText("No video to play it with.")).toBeTruthy();
    expect(editor.getByRole("button", { name: "Play from cue 1" }).hasAttribute("disabled")).toBe(true);
    expect(editor.queryByRole("button", { name: /as scene A/ })).toBeNull();
    await user.dblClick(editor.getByText("[Door creaks] Hello."));
    expect(commands.playSubtitleAt).not.toHaveBeenCalled();

    await user.click(editor.getByRole("tab", { name: "Remove HI" }));
    expect(editor.getByRole("tabpanel").textContent).toContain(
      "Without a video, Process saves the result next to the file as name.no-hi.srt; a file of yours is never overwritten.",
    );

    await user.click(editor.getByRole("button", { name: "More for Noise.srt" }));
    const inEditor = menuItems();
    expect(inEditor).toContain("Show saved file");
    expect(inEditor.some((item) => item?.startsWith("Adjust timing"))).toBe(false);
  });
});

describe("SubtitlesView: Ctrl+click and Compare cues (W3, D209)", () => {
  it("Ctrl+click adds a row to the selection and takes it out again", async () => {
    const { user } = renderTab();
    await user.keyboard("{Control>}");
    await user.click(rowOf("Film.en.srt"));
    await user.click(rowOf("Noise.srt"));
    await user.keyboard("{/Control}");
    expect(box("Select Film.en.srt").checked).toBe(true);
    expect(box("Select Noise.srt").checked).toBe(true);
    await user.keyboard("{Control>}");
    await user.click(rowOf("Noise.srt"));
    await user.keyboard("{/Control}");
    expect(box("Select Noise.srt").checked).toBe(false);
  });

  it("offers Compare cues in the “⋯” of one of two selected rows, with why it cannot", async () => {
    const { user } = renderTab();
    await user.click(box("Select Film.en.srt"));
    await user.click(box("Select Noise.srt"));
    await user.click(screen.getByRole("button", { name: "More for Film.en.srt" }));
    const item = screen.getByRole("menuitem", { name: /Compare cues/ });
    expect(item.getAttribute("aria-disabled")).toBe("true");
    expect(document.body.textContent).toContain("Both must be added to a video");
  });
});
