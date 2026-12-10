import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { commands, type CueRow } from "@/bindings";
import type { BatchRow } from "@/lib/subtitle-batch";
import { ShiftMode } from "./manual-sync-panel";

// mpv answers at once: it stands at 1:01.234 when asked.
const { STANDS_AT } = vi.hoisted(() => ({ STANDS_AT: 61_234 }));
vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  const ok = <T,>(data: T) => vi.fn(() => Promise.resolve({ status: "ok" as const, data }));
  return {
    ...actual,
    commands: {
      ...actual.commands,
      mpvShowAt: ok(null),
      mpvPosition: ok(STANDS_AT),
      mpvPreview: ok(true),
    },
  };
});

const row: BatchRow = {
  key: "row",
  path: "D:\\Film.mkv",
  videoName: "Film.mkv",
  trackId: 1000,
  fileName: "Film.en.srt",
  language: "en",
  cues: 3,
  srt: true,
  missing: false,
  processBlocked: null,
  restoreBlocked: null,
  savedTo: null,
};
const cues: CueRow[] = [
  { index: 1, start: "00:00:10,000", startMs: 10_000, endMs: 11_000, text: "One" },
  { index: 2, start: "00:00:20,000", startMs: 20_000, endMs: 21_000, text: "Two" },
  { index: 3, start: "00:00:30,000", startMs: 30_000, endMs: 31_000, text: "Three" },
];

const lastShow = () => vi.mocked(commands.mpvShowAt).mock.lastCall?.[0];

beforeEach(() => vi.mocked(commands.mpvShowAt).mockClear());

// D186: Shift had no Play to check the shifted lines against the picture.
describe("ShiftMode: Play and Pause", () => {
  it("plays from before the middle line first, then pauses and plays on where mpv stands", async () => {
    const user = userEvent.setup();
    render(
      <ShiftMode row={row} audio={2} blocked={null} playBlocked={null} onShowMpvTools={vi.fn()} cues={cues} onApplied={vi.fn()} />,
    );

    await user.click(screen.getByRole("button", { name: "+1 s" }));
    await user.click(screen.getByRole("button", { name: "Play" }));
    expect(lastShow()).toMatchObject({ atMs: 19_000, paused: false, audioTrackId: 2, retime: { kind: "shift", ms: 1000 } });

    await user.click(await screen.findByRole("button", { name: "Pause" }));
    expect(lastShow()).toMatchObject({ atMs: STANDS_AT, paused: true, retime: { kind: "shift", ms: 1000 } });

    await user.click(await screen.findByRole("button", { name: "Play" }));
    expect(lastShow()).toMatchObject({ atMs: STANDS_AT, paused: false });
    expect(await screen.findByRole("button", { name: "Pause" })).toBeTruthy();
  });

  it("opens the preview again after mpv was closed", async () => {
    const user = userEvent.setup();
    render(
      <ShiftMode row={row} audio={null} blocked={null} playBlocked={null} onShowMpvTools={vi.fn()} cues={cues} onApplied={vi.fn()} />,
    );
    await user.click(screen.getByRole("button", { name: "Play" }));
    vi.mocked(commands.mpvPosition).mockResolvedValueOnce({ status: "ok", data: null });
    await user.click(await screen.findByRole("button", { name: "Pause" }));
    expect(await screen.findByText("mpv was closed; “Play” opens the preview again.")).toBeTruthy();
    await user.click(screen.getByRole("button", { name: "Play" }));
    expect(lastShow()).toMatchObject({ atMs: 18_000, paused: false });
  });
});
