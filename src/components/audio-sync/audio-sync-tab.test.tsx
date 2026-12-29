import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { open } from "@tauri-apps/plugin-dialog";
import { beforeEach, describe, expect, it, vi } from "vitest";
import {
  commands,
  type AlignResult_Serialize,
  type FilePair_Serialize,
  type Job_Serialize,
  type JobState,
  type Track_Serialize,
} from "@/bindings";
import { DEFAULT_LOOK } from "@/lib/audio-view";
import { AudioSyncTab } from "./audio-sync-tab";

vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  return {
    ...actual,
    commands: {
      ...actual.commands,
      allLanguages: vi.fn(),
      speechFromOpen: vi.fn(),
      audioSyncLook: vi.fn(),
      setAudioSyncLook: vi.fn(),
      pairAudioFiles: vi.fn(),
      audioTracks: vi.fn(),
      startAudioAlign: vi.fn(),
      startAudioMerge: vi.fn(),
      cancelJob: vi.fn(),
      audioSyncSound: vi.fn(),
      audioSyncPlay: vi.fn(),
    },
    events: {
      ...actual.events,
      audioPlayChanged: { listen: vi.fn(() => Promise.resolve(() => {})) },
    },
  };
});
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: vi.fn() }));
// Canvas and ResizeObserver, which jsdom lacks; the waves and the chart are checked in the app.
vi.mock("./waveform-dock", () => ({ WaveformDock: () => null }));
vi.mock("./offset-chart", () => ({ OffsetChart: () => null }));

const ok = <T,>(data: T) => ({ status: "ok" as const, data });

const BD = (n: number) => `D:\\BD\\Show.S01E0${n}.BluRay.mkv`;
const WEB = (n: number) => `E:\\WEB\\Show.S01E0${n}.WEB.mkv`;

function audio(id: number, language: string, codec: string, channels: number, isDefault: boolean): Track_Serialize {
  return {
    id,
    kind: "audio",
    codec,
    language: null,
    languageIetf: language,
    name: null,
    channels,
    flags: {
      default: isDefault,
      forced: false,
      enabled: true,
      hearingImpaired: false,
      visualImpaired: false,
      commentary: false,
      original: false,
    },
    cues: null,
    cuesEstimated: false,
    number: id + 1,
    external: null,
    frameDurationNs: null,
    audioProfile: null,
  };
}
const GERMAN = audio(1, "de", "AC-3", 6, true);
const ENGLISH = audio(2, "en", "AAC", 2, false);
const GERMAN_LABEL = "1 · German · AC-3 · 5.1";
const ENGLISH_LABEL = "2 · English · AAC · 2.0";
/** The tracks a file has; two audio tracks unless a test says otherwise. */
let tracksOf = new Map<string, Track_Serialize[]>();

/** Pairs by position, with the code of the first file that has one (the real pairing is tested in `series.rs`). */
function pairByIndex(references: string[], others: string[]): FilePair_Serialize[] {
  const code = (path: string | undefined) => (path === undefined ? null : (/S\d\dE\d\d/.exec(path)?.[0] ?? null));
  return Array.from({ length: Math.max(references.length, others.length) }, (_, i) => ({
    reference: i < references.length ? i : null,
    other: i < others.length ? i : null,
    code: code(references[i]) ?? code(others[i]),
  }));
}

function job(id: number, state: JobState, extra: Partial<Job_Serialize> = {}): Job_Serialize {
  return {
    id,
    kind: "audio-align",
    title: "",
    subject: null,
    track: null,
    state,
    progress: null,
    message: null,
    error: null,
    outcome: null,
    attempts: 1,
    createdAt: null,
    updatedAt: null,
    ...extra,
  };
}

/** A constant offset found by `used` of `of` windows, all exactly on it. */
function aligned(id: number, offsetMs: number, used: number, of = 30): Job_Serialize {
  const result: AlignResult_Serialize = {
    verdict: "constant",
    offsetMs,
    ratio: 1,
    frameRates: null,
    points: Array.from({ length: of }, (_, i) => ({ atMs: i * 10_000, offsetMs, confidence: 2, used: i < used })),
    referenceMs: 1_000_000,
    otherMs: 1_000_000,
    speech: [],
  };
  return job(id, "succeeded", { outcome: { kind: "audioAligned", result } });
}
const merged = (id: number) => job(id, "succeeded", { kind: "audio-merge", outcome: { kind: "audioMerged", path: "D:\\Out\\x.mkv" } });

let alignIds = 100;
let mergeIds = 200;

beforeEach(() => {
  tracksOf = new Map();
  alignIds = 100;
  mergeIds = 200;
  vi.mocked(commands.allLanguages).mockResolvedValue(
    ok([
      { code: "de", name: "German" },
      { code: "en", name: "English" },
    ]),
  );
  vi.mocked(commands.speechFromOpen).mockResolvedValue(ok({ reference: false, other: false }));
  vi.mocked(commands.audioSyncLook).mockResolvedValue(ok(DEFAULT_LOOK));
  vi.mocked(commands.setAudioSyncLook).mockReset().mockResolvedValue(ok(DEFAULT_LOOK));
  vi.mocked(commands.pairAudioFiles)
    .mockReset()
    .mockImplementation((references, others) => Promise.resolve(ok(pairByIndex(references, others))));
  vi.mocked(commands.audioTracks).mockImplementation((path) => Promise.resolve(ok(tracksOf.get(path) ?? [GERMAN, ENGLISH])));
  vi.mocked(commands.startAudioAlign)
    .mockReset()
    .mockImplementation(() => Promise.resolve(ok(++alignIds)));
  vi.mocked(commands.startAudioMerge)
    .mockReset()
    .mockImplementation(() => Promise.resolve(ok(++mergeIds)));
  vi.mocked(commands.cancelJob).mockReset().mockResolvedValue(ok(null));
  vi.mocked(commands.audioSyncSound).mockResolvedValue(ok({ state: "ready" }));
  vi.mocked(commands.audioSyncPlay).mockReset().mockResolvedValue(ok(null));
  vi.mocked(open).mockReset();
});

/** The tab as the window shows it; files are dropped and jobs change from outside, as the app does. */
function renderTab() {
  let jobs: Job_Serialize[] = [];
  let dropped: { paths: string[]; seq: number } | null = null;
  const tab = () => (
    <AudioSyncTab
      active
      jobs={jobs}
      outputDir="D:\Out"
      onChooseOutputDir={() => Promise.resolve(null)}
      dropped={dropped}
      back={null}
    />
  );
  const { rerender } = render(tab());
  return {
    drop: (paths: string[]) => {
      dropped = { paths, seq: (dropped?.seq ?? 0) + 1 };
      rerender(tab());
    },
    setJobs: (next: Job_Serialize[]) => {
      jobs = next;
      rerender(tab());
    },
  };
}

/** A button by its name; a blocked one adds why to it ("Measure all: not possible. …", G5). */
const button = (name: string | RegExp) =>
  screen.getByRole<HTMLButtonElement>("button", {
    name: typeof name === "string" ? (n) => n === name || n.startsWith(`${name}: not possible.`) : name,
  });
/** Off: disabled, or blocked with its reason and still reachable (G5). */
const off = (el: HTMLButtonElement) => el.disabled || el.getAttribute("aria-disabled") === "true";
const measureAll = () => button("Measure all");
const row = (code: string) => {
  const found = screen.getByRole("checkbox", { name: `Add the track of ${code}` }).closest("tr");
  if (found === null) throw new Error(`no row ${code}`);
  return within(found);
};
const tick = (code: string) => screen.getByRole<HTMLInputElement>("checkbox", { name: `Add the track of ${code}` });
const tickAll = () => screen.getByRole<HTMLInputElement>("checkbox", { name: "Tick all episodes, or none" });
const rowTrack = (code: string, side: "reference" | "other release", path: string) =>
  row(code).getByRole<HTMLSelectElement>("combobox", {
    name: `Audio track of the ${side} of ${path.slice(path.lastIndexOf("\\") + 1)}`,
  });
const shownOption = (select: HTMLSelectElement) => select.selectedOptions[0]?.textContent;
const kindSelect = (label: RegExp) => screen.getByLabelText<HTMLSelectElement>(label);

/** Drops the references of `n` episodes, then `others` files with the tracks; waits until the tracks are read. */
async function season(n = 3, others = n) {
  const tab = renderTab();
  tab.drop(Array.from({ length: n }, (_, i) => BD(i + 1)));
  await screen.findByText(`${n} episodes · ${n} references · 0 other releases`);
  tab.drop(Array.from({ length: others }, (_, i) => WEB(i + 1)));
  await screen.findByText(`${n} episodes · ${n} references · ${others} other releases`);
  if (others > 0) await waitFor(() => expect(off(measureAll())).toBe(false));
  return tab;
}

/** "Measure all" for three episodes; S01E01 and S01E02 come out sure, S01E03 not. */
async function measuredSeason() {
  const tab = await season();
  await userEvent.click(measureAll());
  await waitFor(() => expect(commands.startAudioAlign).toHaveBeenCalledTimes(3));
  tab.setJobs([aligned(101, 1250, 30), aligned(102, -480, 29), aligned(103, 900, 20)]);
  return tab;
}

const status = (code: string) => {
  const cells = row(code).getAllByRole("cell");
  return cells[6]?.textContent;
};
const offset = (code: string) => row(code).getAllByRole("cell")[4]?.textContent;

describe("AudioSyncTab: list of episodes and single view (D150)", () => {
  it("lists the episodes once both seasons are dropped, a missing one as “Missing”", async () => {
    await season(3, 2);
    expect(row("S01E01").getByText("Show.S01E01.BluRay.mkv")).toBeTruthy();
    expect(row("S01E01").getByText("Show.S01E01.WEB.mkv")).toBeTruthy();
    expect(row("S01E03").getByText("Missing")).toBeTruthy();
    expect(status("S01E03")).toBe("Missing a file");
    // The second season paired with the rows that missed a partner.
    expect(vi.mocked(commands.pairAudioFiles).mock.lastCall).toEqual([[BD(1), BD(2), BD(3)], [WEB(1), WEB(2)]]);
  });

  it("keeps a single pair in the single view and lists it once a third file is dropped", async () => {
    const tab = renderTab();
    tab.drop([BD(1), WEB(1)]);
    expect(await screen.findByRole("button", { name: "Measure offset" })).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Measure all" })).toBeNull();

    tab.drop([BD(2)]);
    expect(await screen.findByText("2 episodes · 2 references · 1 other releases")).toBeTruthy();
    expect(row("S01E02").getByText("Missing")).toBeTruthy();
  });

  it("adds several files with “Add references…” and clears a group with “Clear …”", async () => {
    await season();
    vi.mocked(open).mockResolvedValue([BD(4), BD(5)]);
    await userEvent.click(button("Add references…"));
    expect(await screen.findByText("5 episodes · 5 references · 3 other releases")).toBeTruthy();
    expect(vi.mocked(open).mock.lastCall?.[0]).toMatchObject({ multiple: true, title: "Add references" });

    await userEvent.click(button("Clear other releases"));
    expect(await screen.findByText("5 episodes · 5 references · 0 other releases")).toBeTruthy();
    expect(row("S01E01").getByText("Missing")).toBeTruthy();
    expect(off(button("Clear other releases"))).toBe(true);
  });

  it("measures every pair in list order and shows waiting, progress, offset and confidence", async () => {
    const tab = await season();
    await userEvent.click(measureAll());
    await waitFor(() => expect(commands.startAudioAlign).toHaveBeenCalledTimes(3));
    expect(vi.mocked(commands.startAudioAlign).mock.calls.map(([request]) => [request.reference, request.other])).toEqual([
      [BD(1), WEB(1)],
      [BD(2), WEB(2)],
      [BD(3), WEB(3)],
    ]);
    expect(vi.mocked(commands.startAudioAlign).mock.calls[0]?.[0]).toMatchObject({ referenceTrack: 1, otherTrack: 1 });
    expect(status("S01E01")).toBe("Waiting…");
    expect(offset("S01E01")).toBe("—");

    tab.setJobs([job(101, "running", { progress: 0.42 }), job(102, "queued"), job(103, "queued")]);
    expect(status("S01E01")).toBe("Measuring… 42 %");
    expect(status("S01E02")).toBe("Waiting…");
    expect(off(measureAll())).toBe(true);
    expect(measureAll().title).toBe("Every pair is measured or being measured.");

    tab.setJobs([aligned(101, 1250, 30), aligned(102, -480, 29), aligned(103, 900, 20)]);
    expect(offset("S01E01")).toBe("+1.250 s");
    expect(offset("S01E02")).toBe("−0.480 s");
    expect(status("S01E01")).toBe("Measured");
    // The bar's percent, with the windows and their spread for the tooltip.
    expect(row("S01E01").getByText("100 %").closest("[title]")?.getAttribute("title")).toBe(
      "30 of 30 windows agree, within ±0 ms",
    );
    expect(row("S01E02").getByText("97 %")).toBeTruthy();
    const unsure = row("S01E03").getByText("67 %");
    expect(unsure.className).toContain("text-warning");
    expect(row("S01E01").getByText("100 %").className).toContain("text-success");
  });

  it("“Stop” cancels the measurements that wait or run", async () => {
    const tab = await season();
    await userEvent.click(measureAll());
    await waitFor(() => expect(commands.startAudioAlign).toHaveBeenCalledTimes(3));
    tab.setJobs([aligned(101, 0, 30), job(102, "running"), job(103, "queued")]);
    await userEvent.click(button("Stop"));
    expect(vi.mocked(commands.cancelJob).mock.calls.map(([id]) => id)).toEqual([102, 103]);
  });

  it("opens an episode by double-click or “Open”, pages through them and shows its own fields", async () => {
    await measuredSeason();
    fireEvent.doubleClick(row("S01E02").getByText("S01E02"));
    expect(button("All episodes")).toBeTruthy();
    expect(screen.getByText("2 of 3")).toBeTruthy();
    expect(screen.getByText("Show.S01E02.BluRay.mkv · Show.S01E02.WEB.mkv")).toBeTruthy();
    const field = () => screen.getByRole<HTMLInputElement>("textbox", { name: "Offset in milliseconds" });
    expect(field().value).toBe("-480");
    // The view itself has the focus, not the back button, so Space plays (D147).
    expect(document.activeElement?.getAttribute("tabindex")).toBe("-1");

    await userEvent.click(button("Next episode"));
    expect(screen.getByText("3 of 3")).toBeTruthy();
    expect(field().value).toBe("900");
    expect(off(button("Next episode"))).toBe(true);
    await userEvent.click(button("Previous episode"));
    expect(field().value).toBe("-480");

    // A changed offset shows in the row.
    await userEvent.clear(field());
    await userEvent.type(field(), "-500");
    await userEvent.click(button("All episodes"));
    expect(offset("S01E02")).toBe("−0.500 s");

    await userEvent.click(row("S01E01").getByRole("button", { name: /^Open/ }));
    expect(screen.getByText("1 of 3")).toBeTruthy();
  });

  it("goes back to the list with Esc and the mouse's back button, not with Esc in a field", async () => {
    await measuredSeason();
    fireEvent.doubleClick(row("S01E01").getByText("S01E01"));
    const field = screen.getByRole("textbox", { name: "Offset in milliseconds" });
    fireEvent.keyDown(field, { key: "Escape" });
    expect(screen.getByText("1 of 3")).toBeTruthy();

    const view = document.activeElement;
    if (!(view instanceof HTMLElement)) throw new Error("nothing focused");
    fireEvent.keyDown(view, { key: "Escape" });
    expect(screen.queryByText("1 of 3")).toBeNull();
    expect(measureAll()).toBeTruthy();

    fireEvent.doubleClick(row("S01E01").getByText("S01E01"));
    fireEvent.mouseUp(screen.getByText("1 of 3"), { button: 3 });
    expect(screen.queryByText("1 of 3")).toBeNull();
  });

  it("does not leave the episode with Esc while “Replace” asks", async () => {
    await measuredSeason();
    fireEvent.doubleClick(row("S01E01").getByText("S01E01"));
    await userEvent.click(screen.getByRole("radio", { name: "Replace source" }));
    await userEvent.click(button("Add track"));
    const replace = button("Replace");
    fireEvent.keyDown(replace, { key: "Escape" });
    expect(screen.getByText("1 of 3")).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Replace" })).toBeNull();
    expect(commands.startAudioMerge).not.toHaveBeenCalled();
  });

  it("plays with Space in an opened episode; the keys of D147 do nothing in the list", async () => {
    await measuredSeason();
    fireEvent.keyDown(document.body, { key: " " });
    // "1" hears the reference, kept half a second later; not in the list.
    fireEvent.keyDown(document.body, { key: "1" });
    await act(() => new Promise((done) => setTimeout(done, 600)));
    expect(commands.audioSyncPlay).not.toHaveBeenCalled();
    expect(commands.setAudioSyncLook).not.toHaveBeenCalled();

    fireEvent.doubleClick(row("S01E01").getByText("S01E01"));
    await waitFor(() => expect(commands.audioSyncSound).toHaveBeenCalledWith(BD(1), 1, WEB(1), 1));
    // The sound answered "ready" once the call above resolved.
    await act(() => Promise.resolve());
    const view = document.activeElement;
    if (!(view instanceof HTMLElement)) throw new Error("nothing focused");
    fireEvent.keyDown(view, { key: " " });
    await waitFor(() => expect(commands.audioSyncPlay).toHaveBeenCalledTimes(1));
    expect(vi.mocked(commands.audioSyncPlay).mock.lastCall?.[0]).toMatchObject({ playing: true, offsetMs: 1250 });
    fireEvent.keyDown(view, { key: "1" });
    await waitFor(() => expect(commands.setAudioSyncLook).toHaveBeenCalledTimes(1));
    expect(vi.mocked(commands.setAudioSyncLook).mock.lastCall?.[0]).toMatchObject({ hear: "reference" });
  });

  it("shows “Written” in the row after “Add track” in the episode", async () => {
    const tab = await measuredSeason();
    fireEvent.doubleClick(row("S01E01").getByText("S01E01"));
    await userEvent.click(button("Add track"));
    await waitFor(() => expect(commands.startAudioMerge).toHaveBeenCalledTimes(1));
    expect(vi.mocked(commands.startAudioMerge).mock.lastCall?.[0]).toMatchObject({
      reference: BD(1),
      other: WEB(1),
      offsetMs: 1250,
      target: "newFile",
    });
    tab.setJobs([aligned(101, 1250, 30), aligned(102, -480, 29), aligned(103, 900, 20), merged(201)]);
    await userEvent.click(button("All episodes"));
    expect(status("S01E01")).toBe("Written");
  });
});

describe("AudioSyncTab: another file in a row (D150 addendum)", () => {
  const field = () => screen.getByRole<HTMLInputElement>("textbox", { name: "Offset in milliseconds" });
  /** "Choose…" of the second file of the opened episode. */
  async function chooseOther(path: string) {
    vi.mocked(open).mockResolvedValue(path);
    await userEvent.click(screen.getAllByRole("button", { name: /^Choose…/ })[1]);
    await screen.findAllByText((text) => text.includes(path.slice(path.lastIndexOf("\\") + 1)));
  }

  it("drops the offset typed for the old file", async () => {
    await measuredSeason();
    fireEvent.doubleClick(row("S01E01").getByText("S01E01"));
    await userEvent.clear(field());
    await userEvent.type(field(), "1251");
    await chooseOther(WEB(9));
    expect(field().value).toBe("0");
  });

  it("does not take a track whose adding starts late as written for the new file", async () => {
    const tab = await measuredSeason();
    let started: (answer: { status: "ok"; data: number }) => void = () => {};
    vi.mocked(commands.startAudioMerge).mockReturnValue(new Promise((resolve) => (started = resolve)));
    fireEvent.doubleClick(row("S01E01").getByText("S01E01"));
    await userEvent.click(button("Add track"));
    await chooseOther(WEB(9));
    await act(async () => started(ok(201)));
    tab.setJobs([aligned(101, 1250, 30), aligned(102, -480, 29), aligned(103, 900, 20), merged(201)]);
    await userEvent.click(button("All episodes"));
    expect(status("S01E01")).not.toBe("Written");
  });
});

describe("AudioSyncTab: ticks and “Add tracks to N files” (D151)", () => {
  it("ticks only the sure episodes after measuring; the header ticks all or none", async () => {
    const tab = await season();
    expect(offset("S01E01")).toBe("—");
    expect(tick("S01E01").checked).toBe(false);
    await userEvent.click(measureAll());
    await waitFor(() => expect(commands.startAudioAlign).toHaveBeenCalledTimes(3));
    tab.setJobs([aligned(101, 1250, 30), aligned(102, -480, 29), aligned(103, 900, 20)]);

    expect([tick("S01E01").checked, tick("S01E02").checked, tick("S01E03").checked]).toEqual([true, true, false]);
    expect(tickAll().indeterminate).toBe(true);
    expect(screen.getByText("2 ticked · 2 ready")).toBeTruthy();
    expect(off(button("Add tracks to 2 files"))).toBe(false);

    await userEvent.click(tickAll());
    expect([tick("S01E01").checked, tick("S01E02").checked, tick("S01E03").checked]).toEqual([true, true, true]);
    expect(tickAll().indeterminate).toBe(false);
    expect(tickAll().checked).toBe(true);
    await userEvent.click(tickAll());
    expect([tick("S01E01").checked, tick("S01E02").checked, tick("S01E03").checked]).toEqual([false, false, false]);
    expect(off(button("Add tracks to 0 files"))).toBe(true);
  });

  it("does not open the episode on a double-click on a box or a track choice", async () => {
    await measuredSeason();
    fireEvent.doubleClick(tick("S01E01"));
    fireEvent.doubleClick(rowTrack("S01E01", "reference", BD(1)));
    expect(screen.queryByRole("button", { name: "All episodes" })).toBeNull();
  });

  it("leaves out a ticked episode without an offset and says why", async () => {
    await season();
    await userEvent.click(tick("S01E02"));
    expect(status("S01E02")).toBe("Measure first or type the offset");
    expect(row("S01E02").getByText("Measure first or type the offset").closest("[title]")?.className).toContain(
      "text-warning",
    );
    expect(screen.getByText("1 ticked · 0 ready")).toBeTruthy();
    const add = button("Add tracks to 0 files");
    expect(off(add)).toBe(true);
    expect(add.title).toBe("Tick measured episodes; their tracks are added from here");
    expect(status("S01E01")).toBe("Not measured");
  });

  it("“Checked” in an episode follows the row's tick and the other way round", async () => {
    await measuredSeason();
    fireEvent.doubleClick(row("S01E03").getByText("S01E03"));
    const checked = () => screen.getByRole<HTMLInputElement>("checkbox", { name: "Checked" });
    expect(checked().checked).toBe(false);
    await userEvent.click(checked());
    await userEvent.click(button("All episodes"));
    expect(tick("S01E03").checked).toBe(true);
    await userEvent.click(tick("S01E01"));
    fireEvent.doubleClick(row("S01E01").getByText("S01E01"));
    expect(checked().checked).toBe(false);
  });

  it("gives every episode the language and name of the list unless typed in the episode", async () => {
    await measuredSeason();
    // Not "de": the tracks' own language would hide that the list's one is not taken.
    await userEvent.type(screen.getByRole("textbox", { name: "Language" }), "de-CH");
    await userEvent.type(screen.getByRole("textbox", { name: "Name" }), "Deutsch");

    fireEvent.doubleClick(row("S01E01").getByText("S01E01"));
    const language = () => screen.getByRole<HTMLInputElement>("textbox", { name: "Language of the new track" });
    const name = () => screen.getByRole<HTMLInputElement>("textbox", { name: "Name of the new track" });
    expect(language().value).toBe("de-CH");
    expect(name().value).toBe("Deutsch");
    await userEvent.clear(language());
    await userEvent.type(language(), "gsw");
    await userEvent.click(button("Next episode"));
    expect(language().value).toBe("de-CH");
    await userEvent.click(button("All episodes"));

    await userEvent.click(button("Add tracks to 2 files"));
    await waitFor(() => expect(commands.startAudioMerge).toHaveBeenCalledTimes(2));
    expect(vi.mocked(commands.startAudioMerge).mock.calls.map(([r]) => [r.reference, r.language, r.name])).toEqual([
      [BD(1), "gsw", "Deutsch"],
      [BD(2), "de-CH", "Deutsch"],
    ]);
  });

  it("adds the ticked tracks one job each as new files; written rows are no longer ticked", async () => {
    const tab = await measuredSeason();
    await userEvent.click(button("Add tracks to 2 files"));
    await waitFor(() => expect(commands.startAudioMerge).toHaveBeenCalledTimes(2));
    expect(vi.mocked(commands.startAudioMerge).mock.calls.map(([r]) => r)).toEqual([
      expect.objectContaining({ reference: BD(1), other: WEB(1), otherTrack: 1, offsetMs: 1250, target: "newFile", folder: { kind: "outputFolder" } }),
      expect.objectContaining({ reference: BD(2), other: WEB(2), otherTrack: 1, offsetMs: -480, target: "newFile" }),
    ]);
    const measuredJobs = [aligned(101, 1250, 30), aligned(102, -480, 29), aligned(103, 900, 20)];
    tab.setJobs([...measuredJobs, job(201, "running", { progress: 0.5 }), job(202, "queued")]);
    expect(status("S01E01")).toBe("Adding the track…");
    expect(status("S01E02")).toBe("Waiting…");
    expect(off(button("Clear references"))).toBe(true);

    // "Stop" cancels the writing too.
    await userEvent.click(button("Stop"));
    expect(vi.mocked(commands.cancelJob).mock.calls.map(([id]) => id)).toEqual([201, 202]);

    tab.setJobs([...measuredJobs, merged(201), merged(202)]);
    expect(status("S01E01")).toBe("Written");
    expect(status("S01E02")).toBe("Written");
    expect([tick("S01E01").checked, tick("S01E02").checked]).toEqual([false, false]);
    expect(screen.getByText("0 ticked · 0 ready")).toBeTruthy();
  });

  it("asks before replacing the references; Esc cancels, “Replace” replaces", async () => {
    await measuredSeason();
    await userEvent.click(screen.getByRole("radio", { name: "Replace source" }));
    await userEvent.click(button("Add tracks to 2 files"));
    const question = screen.getByRole("group", { name: "Replace the references" });
    expect(within(question).getByText(/^Replace 2 references\? The originals go to the Recycle Bin/)).toBeTruthy();
    fireEvent.keyDown(within(question).getByRole("button", { name: "Replace" }), { key: "Escape" });
    expect(screen.queryByRole("group", { name: "Replace the references" })).toBeNull();
    expect(commands.startAudioMerge).not.toHaveBeenCalled();

    await userEvent.click(button("Add tracks to 2 files"));
    await userEvent.click(button("Replace"));
    await waitFor(() => expect(commands.startAudioMerge).toHaveBeenCalledTimes(2));
    expect(vi.mocked(commands.startAudioMerge).mock.calls.map(([r]) => r.target)).toEqual(["replaceSource", "replaceSource"]);
  });

  it("does not replace a reference that is no MKV and says why", async () => {
    const tab = renderTab();
    const mp4 = "D:\\BD\\Show.S01E02.BluRay.mp4";
    tab.drop([BD(1), mp4, BD(3)]);
    await screen.findByText("3 episodes · 3 references · 0 other releases");
    tab.drop([WEB(1), WEB(2), WEB(3)]);
    await waitFor(() => expect(off(measureAll())).toBe(false));
    await userEvent.click(measureAll());
    await waitFor(() => expect(commands.startAudioAlign).toHaveBeenCalledTimes(3));
    tab.setJobs([aligned(101, 0, 30), aligned(102, 0, 30), aligned(103, 0, 30)]);
    expect(screen.getByText("3 ticked · 3 ready")).toBeTruthy();
    await userEvent.click(screen.getByRole("radio", { name: "Replace source" }));
    expect(status("S01E02")).toBe("Only an MKV file can be replaced; choose “New file”.");
    expect(status("S01E01")).toBe("Measured");
    expect(screen.getByText("3 ticked · 2 ready")).toBeTruthy();
    await userEvent.click(button("Add tracks to 2 files"));
    await userEvent.click(button("Replace"));
    await waitFor(() => expect(commands.startAudioMerge).toHaveBeenCalledTimes(2));
    expect(vi.mocked(commands.startAudioMerge).mock.calls.map(([r]) => r.reference)).toEqual([BD(1), BD(3)]);
  });
});

describe("AudioSyncTab: track choice for all episodes and per episode (D152)", () => {
  it("measures every row with the kind chosen for all; finished measurements count again when switched back", async () => {
    const tab = await season();
    await userEvent.click(measureAll());
    await waitFor(() => expect(commands.startAudioAlign).toHaveBeenCalledTimes(3));
    tab.setJobs([aligned(101, 1250, 30), aligned(102, -480, 29), job(103, "running")]);

    const sync = kindSelect(/^Sync against/);
    await userEvent.selectOptions(sync, within(sync).getByRole("option", { name: "English · AAC · 2.0 — 3 of 3 files" }));
    expect(shownOption(rowTrack("S01E01", "other release", WEB(1)))).toBe(`As for all: ${ENGLISH_LABEL}`);
    expect(shownOption(rowTrack("S01E01", "reference", BD(1)))).toBe(`As for all: ${GERMAN_LABEL}`);
    expect([status("S01E01"), status("S01E02"), status("S01E03")]).toEqual(["Not measured", "Not measured", "Not measured"]);
    // Only the measurement still running was for the old tracks.
    expect(vi.mocked(commands.cancelJob).mock.calls.map(([id]) => id)).toEqual([103]);

    // Back to the default tracks before measuring again: the finished measurements count again.
    await userEvent.selectOptions(sync, within(sync).getByRole("option", { name: "Default track of each file" }));
    expect(status("S01E01")).toBe("Measured");
    expect(offset("S01E02")).toBe("−0.480 s");

    await userEvent.selectOptions(sync, within(sync).getByRole("option", { name: "English · AAC · 2.0 — 3 of 3 files" }));
    await userEvent.click(measureAll());
    await waitFor(() => expect(commands.startAudioAlign).toHaveBeenCalledTimes(6));
    expect(vi.mocked(commands.startAudioAlign).mock.calls.slice(3).map(([r]) => [r.reference, r.referenceTrack, r.otherTrack])).toEqual([
      [BD(1), 1, 2],
      [BD(2), 1, 2],
      [BD(3), 1, 2],
    ]);
  });

  it("warns of a file without the kind chosen and leaves it out of “Add tracks”", async () => {
    tracksOf.set(WEB(2), [GERMAN]);
    const tab = await season();
    await userEvent.click(measureAll());
    await waitFor(() => expect(commands.startAudioAlign).toHaveBeenCalledTimes(3));
    tab.setJobs([aligned(101, 0, 30), aligned(102, 0, 30), aligned(103, 0, 30)]);

    const sync = kindSelect(/^Sync against/);
    await userEvent.selectOptions(sync, within(sync).getByRole("option", { name: "English · AAC · 2.0 — 2 of 3 files" }));
    expect(row("S01E02").getByText("No such track here; default used")).toBeTruthy();
    expect(row("S01E01").queryByText("No such track here; default used")).toBeNull();
    // Measured with its default track, still sure, but the kind to add is missing.
    expect(status("S01E02")).toBe("No track of the kind chosen for all; choose one for this episode");
    expect(screen.getByText("1 ticked · 0 ready")).toBeTruthy();
  });

  it("keeps a track chosen in a row while the choice for all changes, until “As for all”", async () => {
    await measuredSeason();
    const reference = () => rowTrack("S01E02", "reference", BD(2));
    await userEvent.selectOptions(reference(), within(reference()).getByRole("option", { name: GERMAN_LABEL }));
    expect(reference().title).toBe(`Chosen for this episode: ${GERMAN_LABEL}`);
    expect(reference().className).toContain("border-primary");
    expect(status("S01E02")).toBe("Measured");

    const all = kindSelect(/^Reference track/);
    await userEvent.selectOptions(all, within(all).getByRole("option", { name: "English · AAC · 2.0 — 3 of 3 files" }));
    expect(shownOption(rowTrack("S01E01", "reference", BD(1)))).toBe(`As for all: ${ENGLISH_LABEL}`);
    expect(status("S01E01")).toBe("Not measured");
    expect(reference().value).toBe("1");
    expect(status("S01E02")).toBe("Measured");

    await userEvent.selectOptions(reference(), within(reference()).getByRole("option", { name: /^As for all/ }));
    expect(shownOption(reference())).toBe(`As for all: ${ENGLISH_LABEL}`);
    expect(reference().className).not.toContain("border-primary");
    expect(status("S01E02")).toBe("Not measured");
  });

  it("a track chosen in a row is not measured until measured again", async () => {
    await measuredSeason();
    const other = rowTrack("S01E01", "other release", WEB(1));
    await userEvent.selectOptions(other, within(other).getByRole("option", { name: ENGLISH_LABEL }));
    expect(status("S01E01")).toBe("Not measured");
    expect(offset("S01E01")).toBe("—");
    expect(status("S01E02")).toBe("Measured");
    await userEvent.click(measureAll());
    await waitFor(() => expect(commands.startAudioAlign).toHaveBeenCalledTimes(4));
    expect(vi.mocked(commands.startAudioAlign).mock.lastCall?.[0]).toMatchObject({ reference: BD(1), otherTrack: 2 });
  });

  it("shares the track choice of an episode between its view and its row", async () => {
    await measuredSeason();
    fireEvent.doubleClick(row("S01E01").getByText("S01E01"));
    const inEpisode = () => screen.getByRole<HTMLSelectElement>("combobox", { name: "Audio track of the reference" });
    expect(shownOption(inEpisode())).toBe(`As for all episodes (${GERMAN_LABEL})`);
    await userEvent.selectOptions(inEpisode(), within(inEpisode()).getByRole("option", { name: ENGLISH_LABEL }));
    await userEvent.click(button("All episodes"));
    expect(rowTrack("S01E01", "reference", BD(1)).value).toBe("2");

    fireEvent.doubleClick(row("S01E01").getByText("S01E01"));
    await userEvent.selectOptions(inEpisode(), within(inEpisode()).getByRole("option", { name: /^As for all episodes/ }));
    await userEvent.click(button("All episodes"));
    expect(shownOption(rowTrack("S01E01", "reference", BD(1)))).toBe(`As for all: ${GERMAN_LABEL}`);
  });
});

/** Another speed (PAL 25 → 23.976 fps) found by all of `of` windows, all on its sloped line (D174). */
function tempoAligned(id: number, offsetMs: number, of = 30): Job_Serialize {
  const result: AlignResult_Serialize = {
    verdict: "tempo",
    offsetMs,
    ratio: 1.0427,
    frameRates: [25, 23.976023976],
    points: Array.from({ length: of }, (_, i) => ({ atMs: i * 10_000, offsetMs: offsetMs + i * 427, confidence: 2, used: true })),
    referenceMs: 1_000_000,
    otherMs: 959_000,
    speech: [],
  };
  return job(id, "succeeded", { outcome: { kind: "audioAligned", result } });
}

describe("AudioSyncTab: stretching a track at another speed (D174)", () => {
  /** S01E01 runs at another speed, S01E02 and S01E03 have a constant offset. */
  async function palSeason() {
    const tab = await season();
    await userEvent.click(measureAll());
    await waitFor(() => expect(commands.startAudioAlign).toHaveBeenCalledTimes(3));
    tab.setJobs([tempoAligned(101, 834), aligned(102, -480, 29), aligned(103, 900, 30)]);
    return tab;
  }
  const stretch = () => screen.getByRole<HTMLInputElement>("checkbox", { name: "Stretch 25 → 23.976 fps" });
  const field = () => screen.getByRole<HTMLInputElement>("textbox", { name: "Offset in milliseconds" });

  it("stretches by default: the offset is taken and “Add track” asks for Resample and FLAC", async () => {
    await palSeason();
    fireEvent.doubleClick(row("S01E01").getByText("S01E01"));
    expect(stretch().checked).toBe(true);
    expect(field().value).toBe("834");
    expect(screen.queryByText(/drift apart/)).toBeNull();
    await userEvent.click(button("Add track"));
    await waitFor(() => expect(commands.startAudioMerge).toHaveBeenCalledTimes(1));
    expect(vi.mocked(commands.startAudioMerge).mock.lastCall?.[0]).toMatchObject({
      reference: BD(1),
      offsetMs: 834,
      speed: { ratio: 1.0427, pitch: "resample", format: "flac" },
    });
  });

  it("sends the pitch and format chosen", async () => {
    await palSeason();
    fireEvent.doubleClick(row("S01E01").getByText("S01E01"));
    await userEvent.click(screen.getByRole("radio", { name: "Keep pitch" }));
    await userEvent.selectOptions(screen.getByRole("combobox", { name: "Format of a stretched track" }), "opus");
    await userEvent.click(button("Add track"));
    await waitFor(() => expect(commands.startAudioMerge).toHaveBeenCalledTimes(1));
    expect(vi.mocked(commands.startAudioMerge).mock.lastCall?.[0]).toMatchObject({
      speed: { ratio: 1.0427, pitch: "keepPitch", format: "opus" },
    });
  });

  it("only moves the track once stretching is off, and warns", async () => {
    await palSeason();
    fireEvent.doubleClick(row("S01E01").getByText("S01E01"));
    await userEvent.click(stretch());
    expect(screen.getByText(/drift apart/)).toBeTruthy();
    expect(screen.queryByRole("radio", { name: "Keep pitch" })).toBeNull();
    // The offset of the stretched track no longer fills the field.
    expect(field().value).toBe("0");
    await userEvent.type(field(), "{backspace}700");
    await userEvent.click(button("Add track"));
    await waitFor(() => expect(commands.startAudioMerge).toHaveBeenCalledTimes(1));
    expect(vi.mocked(commands.startAudioMerge).mock.lastCall?.[0]).toMatchObject({ offsetMs: 700, speed: null });
  });

  it("shows no speed for a constant offset and asks for no stretch", async () => {
    await palSeason();
    fireEvent.doubleClick(row("S01E02").getByText("S01E02"));
    expect(screen.queryByRole("checkbox", { name: /^Stretch/ })).toBeNull();
    await userEvent.click(button("Add track"));
    await waitFor(() => expect(commands.startAudioMerge).toHaveBeenCalledTimes(1));
    expect(vi.mocked(commands.startAudioMerge).mock.lastCall?.[0]).toMatchObject({ offsetMs: -480, speed: null });
  });

  it("ticks a sure episode at another speed and writes each with its own stretch", async () => {
    await palSeason();
    expect(tick("S01E01").checked).toBe(true);
    await userEvent.click(screen.getByRole("radio", { name: "Keep pitch" }));
    await userEvent.click(button("Add tracks to 3 files"));
    await waitFor(() => expect(commands.startAudioMerge).toHaveBeenCalledTimes(3));
    expect(vi.mocked(commands.startAudioMerge).mock.calls.map(([r]) => [r.reference, r.offsetMs, r.speed])).toEqual([
      [BD(1), 834, { ratio: 1.0427, pitch: "keepPitch", format: "flac" }],
      [BD(2), -480, null],
      [BD(3), 900, null],
    ]);
  });
});

describe("AudioSyncTab: the measurement beside the settings, sizes kept (D175)", () => {
  const files = () => button("Files");
  const savedLast = () => vi.mocked(commands.setAudioSyncLook).mock.lastCall?.[0];
  const separator = (name: string) => screen.getByRole("separator", { name });
  /** A single pair whose tracks are read. */
  async function pair() {
    const tab = renderTab();
    tab.drop([BD(1), WEB(1)]);
    await screen.findByRole("combobox", { name: "Audio track of the other release" });
    return tab;
  }

  it("folds the files and the chart away, keeps that, and “Reset layout” brings them back", async () => {
    await pair();
    expect(files().getAttribute("aria-expanded")).toBe("true");
    await userEvent.click(files());
    expect(screen.queryByRole("combobox", { name: "Audio track of the reference" })).toBeNull();
    expect(screen.getByText(`Reference · ${GERMAN_LABEL}`)).toBeTruthy();
    await waitFor(() => expect(savedLast()).toMatchObject({ filesOpen: false }));

    const chart = button("Offset over time");
    expect(separator("Resize the offset chart")).toBeTruthy();
    await userEvent.click(chart);
    expect(chart.getAttribute("aria-expanded")).toBe("false");
    expect(screen.queryByRole("separator", { name: "Resize the offset chart" })).toBeNull();
    await waitFor(() => expect(savedLast()).toMatchObject({ filesOpen: false, chartOpen: false }));

    await userEvent.click(button("Reset layout"));
    expect(screen.getByRole("combobox", { name: "Audio track of the reference" })).toBeTruthy();
    await waitFor(() =>
      expect(savedLast()).toMatchObject({ filesOpen: true, chartOpen: true, settingsWidth: 400, chartHeight: 250 }),
    );
  });

  it("keeps the files open while one is missing", async () => {
    vi.mocked(commands.audioSyncLook).mockResolvedValue(ok({ ...DEFAULT_LOOK, filesOpen: false }));
    const tab = renderTab();
    tab.drop([BD(1)]);
    expect(await screen.findByRole("combobox", { name: "Audio track of the reference" })).toBeTruthy();
    expect(off(files())).toBe(true);
    expect(files().getAttribute("aria-expanded")).toBe("true");
  });

  it("starts with the kept sizes and saves the size a line is dragged to; a double-click resets it", async () => {
    vi.mocked(commands.audioSyncLook).mockResolvedValue(ok({ ...DEFAULT_LOOK, settingsWidth: 500, chartHeight: 180 }));
    // jsdom has no pointer capture.
    HTMLElement.prototype.setPointerCapture = vi.fn();
    HTMLElement.prototype.releasePointerCapture = vi.fn();
    await pair();
    await waitFor(() => expect(separator("Resize the settings").getAttribute("aria-valuenow")).toBe("500"));
    expect(separator("Resize the offset chart").getAttribute("aria-valuenow")).toBe("180");
    // The lines take the focus (ta04 A10); the arrows resize only while one has it, else they stay with the waves (D147).
    expect(separator("Resize the settings").getAttribute("tabindex")).toBe("0");

    // Dragging the line 100 px to the left makes the settings 100 px wider; up to 640.
    const line = separator("Resize the settings");
    fireEvent.pointerDown(line, { button: 0, pointerId: 1, clientX: 1000 });
    fireEvent.pointerMove(line, { pointerId: 1, clientX: 900 });
    expect(line.getAttribute("aria-valuenow")).toBe("600");
    fireEvent.pointerUp(line, { pointerId: 1, clientX: 600 });
    await waitFor(() => expect(savedLast()).toMatchObject({ settingsWidth: 640 }));

    const chartLine = separator("Resize the offset chart");
    fireEvent.pointerDown(chartLine, { button: 0, pointerId: 2, clientY: 300 });
    fireEvent.pointerUp(chartLine, { pointerId: 2, clientY: 340 });
    await waitFor(() => expect(savedLast()).toMatchObject({ settingsWidth: 640, chartHeight: 220 }));

    fireEvent.doubleClick(separator("Resize the settings"));
    await waitFor(() => expect(savedLast()).toMatchObject({ settingsWidth: 400, chartHeight: 220 }));

    // By keyboard (ta04 A10): the arrows grow and shrink by 16 px, Home sets the default.
    chartLine.focus();
    fireEvent.keyDown(chartLine, { key: "ArrowDown" });
    await waitFor(() => expect(savedLast()).toMatchObject({ chartHeight: 236 }));
    fireEvent.keyDown(chartLine, { key: "Home" });
    await waitFor(() => expect(savedLast()).toMatchObject({ chartHeight: 250 }));
  });
});
