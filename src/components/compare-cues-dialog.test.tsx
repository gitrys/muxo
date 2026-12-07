import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { commands, type CueRow, type Job_Serialize, type JobState, type TrackCues } from "@/bindings";
import type { CompareTrack } from "@/lib/cue-compare";
import { CompareCuesDialog } from "./compare-cues-dialog";

// The job list as the backend sends it (`JobsChanged`); the tests push new states through it.
const { heard } = vi.hoisted(() => ({
  heard: { send: null as ((event: { payload: { jobs: Job_Serialize[] } }) => void) | null },
}));
vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  return {
    ...actual,
    commands: {
      ...actual.commands,
      readTrackCues: vi.fn(),
      cancelJob: vi.fn(() => Promise.resolve({ status: "ok" as const, data: null })),
      jobsSnapshot: vi.fn(() => Promise.resolve({ status: "ok" as const, data: { jobs: [] } })),
    },
    events: {
      ...actual.events,
      jobsChanged: {
        listen: vi.fn((handler: (event: { payload: { jobs: Job_Serialize[] } }) => void) => {
          heard.send = handler;
          return Promise.resolve(() => {});
        }),
      },
    },
  };
});

const PATH = "D:\\Home for Christmas\\S03E01.mkv";
const cue = (index: number, startMs: number, text: string): CueRow => ({
  index,
  start: `00:00:${String(startMs / 1000).padStart(2, "0")},000`,
  startMs,
  endMs: startMs + 1500,
  text,
});
// A has a cue B lacks, between two the tracks share.
const cuesA = [cue(1, 10_000, "Hello there."), cue(2, 20_000, "Only in A."), cue(3, 30_000, "How are you?"), cue(4, 40_000, "Goodbye.")];
const cuesB = [cue(1, 10_000, "Hello there."), cue(2, 30_000, "How are you?"), cue(3, 40_000, "Goodbye.")];
const cuesGerman = [cue(1, 10_000, "Hallo."), cue(2, 30_000, "Wie geht es dir?"), cue(3, 40_000, "Tschüss.")];
const answers: Record<number, TrackCues> = {
  14: { kind: "ready", cues: cuesA },
  15: { kind: "ready", cues: cuesB },
  16: { kind: "ready", cues: cuesGerman },
};

// The German track comes first in the file: B still starts at the other "Full English".
const tracks: CompareTrack[] = [
  { id: 14, language: "en", kind: "full", label: "Track 14 · Full English" },
  { id: 16, language: "de", kind: "full", label: "Track 16 · German" },
  { id: 15, language: "en", kind: "full", label: "Track 15 · Full English" },
];
const first = tracks[0];

function job(state: JobState, message: string | null): Job_Serialize {
  return {
    id: 7,
    kind: "subtitle-extract",
    title: "Read the subtitles",
    subject: PATH,
    track: null,
    state,
    progress: null,
    message,
    error: null,
    outcome: null,
    attempts: 1,
    createdAt: null,
    updatedAt: null,
  };
}

beforeEach(() => {
  heard.send = null;
  vi.mocked(commands.cancelJob).mockClear();
  vi.mocked(commands.readTrackCues).mockReset();
  vi.mocked(commands.readTrackCues).mockImplementation((_path, trackId) =>
    Promise.resolve({ status: "ok", data: answers[trackId] ?? { kind: "ready", cues: [] } }),
  );
});

function renderDialog() {
  const onClose = vi.fn();
  render(<CompareCuesDialog path={PATH} fileName="S03E01.mkv" tracks={tracks} first={first} onClose={onClose} />);
  return { onClose, user: userEvent.setup() };
}

/** The table's rows below its head, each as its cells' text. */
function tableRows(): string[][] {
  const [, ...body] = within(screen.getByRole("table")).getAllByRole("row");
  return body.map((row) => within(row).getAllByRole("cell").map((cell) => cell.textContent ?? ""));
}
const summary = () => screen.findByText(/same ·|only in A|different text/);
const trackB = () => screen.getByRole<HTMLSelectElement>("combobox", { name: "B" });

describe("CompareCuesDialog (D159)", () => {
  it("compares A with the preselected B: counts, timing, and the cues row by row", async () => {
    renderDialog();
    expect(screen.getByRole("dialog", { name: "Compare cues" })).toBeTruthy();
    expect(trackB().value).toBe("15");
    expect(Array.from(trackB().options).map((o) => o.textContent)).toEqual(["Track 16 · German", "Track 15 · Full English"]);

    expect((await summary()).textContent).toBe("3 same · 1 only in A · Same timing");
    expect(commands.readTrackCues).toHaveBeenCalledWith(PATH, 14);
    expect(commands.readTrackCues).toHaveBeenCalledWith(PATH, 15);
    expect(screen.getByText("Track 14 · Full English").textContent).toBe("Track 14 · Full English · 4 cues");
    expect(screen.getByText("3 cues")).toBeTruthy();

    // The same cues share a row; A's extra cue has an empty B side, in its place by time.
    expect(tableRows()).toEqual([
      ["Same", "1 00:00:10,000", "Hello there.", "1 00:00:10,000", "Hello there."],
      ["Only A", "2 00:00:20,000", "Only in A.", "", ""],
      ["Same", "3 00:00:30,000", "How are you?", "2 00:00:30,000", "How are you?"],
      ["Same", "4 00:00:40,000", "Goodbye.", "3 00:00:40,000", "Goodbye."],
    ]);
  });

  it("“Only differences” hides the same cues; the filter looks at both sides", async () => {
    const { user } = renderDialog();
    await summary();

    await user.click(screen.getByRole("checkbox", { name: "Only differences" }));
    expect(tableRows().map((row) => row[0])).toEqual(["Only A"]);
    await user.click(screen.getByRole("checkbox", { name: "Only differences" }));

    await user.type(screen.getByRole("searchbox", { name: "Filter the cues" }), "goodbye");
    expect(tableRows().map((row) => row[2])).toEqual(["Goodbye."]);
    await user.click(screen.getByRole("checkbox", { name: "Only differences" }));
    expect(tableRows()).toEqual([["No cue matches the filter."]]);
  });

  it("says when only differences are asked for and there are none", async () => {
    vi.mocked(commands.readTrackCues).mockImplementation(() =>
      Promise.resolve({ status: "ok", data: { kind: "ready", cues: cuesB } }),
    );
    const { user } = renderDialog();
    expect((await summary()).textContent).toBe("3 same · Same timing");
    await user.click(screen.getByRole("checkbox", { name: "Only differences" }));
    expect(tableRows()).toEqual([["The tracks have the same cues."]]);
  });

  it("reads another B when it is changed", async () => {
    const { user } = renderDialog();
    await summary();
    await user.selectOptions(trackB(), "Track 16 · German");

    expect(commands.readTrackCues).toHaveBeenLastCalledWith(PATH, 16);
    expect((await screen.findByText(/different text/)).textContent).toBe("3 different text · 1 only in A · Same timing");
    expect(tableRows().map((row) => [row[0], row[4]])).toEqual([
      ["Text", "Hallo."],
      ["Only A", ""],
      ["Text", "Wie geht es dir?"],
      ["Text", "Tschüss."],
    ]);

    // The filter finds a cue by B's text too.
    await user.type(screen.getByRole("searchbox", { name: "Filter the cues" }), "tschüss");
    expect(tableRows().map((row) => [row[2], row[4]])).toEqual([["Goodbye.", "Tschüss."]]);
  });

  it("shows a track read by a job with its progress and Cancel, then compares", async () => {
    let reading = true;
    vi.mocked(commands.readTrackCues).mockImplementation((_path, trackId) =>
      Promise.resolve({
        status: "ok",
        data: trackId === 15 && reading ? { kind: "reading", job: 7 } : (answers[trackId] ?? { kind: "ready", cues: [] }),
      }),
    );
    const { user } = renderDialog();

    expect((await screen.findByRole("status")).textContent).toBe("B: Waiting to read the whole file for the subtitle…");
    act(() => heard.send?.({ payload: { jobs: [job("running", "Reading the file… 40 %")] } }));
    expect(screen.getByRole("status").textContent).toBe("B: Reading the file… 40 %");
    expect(screen.queryByRole("table")).toBeNull();

    await user.click(screen.getByRole("button", { name: "Cancel" }));
    expect(commands.cancelJob).toHaveBeenCalledWith(7);

    reading = false;
    act(() => heard.send?.({ payload: { jobs: [job("succeeded", "Done.")] } }));
    expect((await summary()).textContent).toBe("3 same · 1 only in A · Same timing");
  });

  it("names a read that was cancelled", async () => {
    vi.mocked(commands.readTrackCues).mockImplementation((_path, trackId) =>
      Promise.resolve({
        status: "ok",
        data: trackId === 15 ? { kind: "reading", job: 7 } : (answers[trackId] ?? { kind: "ready", cues: [] }),
      }),
    );
    renderDialog();
    await screen.findByRole("status");
    act(() => heard.send?.({ payload: { jobs: [job("cancelled", null)] } }));
    expect(screen.getByRole("alert").textContent).toBe("B: Reading the cues was cancelled.");
    expect(screen.getByRole("button", { name: "Read again" })).toBeTruthy();
  });

  it("closes on Escape; Tab reaches B, the filter and “Only differences”", async () => {
    const { onClose, user } = renderDialog();
    await summary();
    const reached = new Set<Element | null>();
    for (let i = 0; i < 6; i += 1) {
      await user.tab();
      reached.add(document.activeElement);
    }
    expect(reached.has(trackB())).toBe(true);
    expect(reached.has(screen.getByRole("searchbox", { name: "Filter the cues" }))).toBe(true);
    expect(reached.has(screen.getByRole("checkbox", { name: "Only differences" }))).toBe(true);

    await user.keyboard("{Escape}");
    expect(onClose).toHaveBeenCalledTimes(1);
  });
});
