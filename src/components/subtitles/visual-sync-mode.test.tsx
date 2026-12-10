import { useState } from "react";
import { fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { commands, type CueRow } from "@/bindings";
import type { BatchRow } from "@/lib/subtitle-batch";
import { startVisual, type SceneKey } from "@/lib/visual-sync";
import { VisualSyncMode } from "./visual-sync-mode";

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
      mpvStep: ok(STANDS_AT),
      retimeCheck: ok(null),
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

/** The mode as the Subtitles tab shows it; saving a play length waits for `save`. */
function Visual({ start, save }: { start: Record<SceneKey, number>; save: () => Promise<void> }) {
  const [visual, setVisual] = useState(() => startVisual(row.key));
  const [playMs, setPlayMs] = useState(start);
  return (
    <VisualSyncMode
      row={row}
      audio={null}
      blocked={null}
      playBlocked={null}
      onShowMpvTools={vi.fn()}
      cues={cues}
      visual={visual}
      onVisual={(update) => setVisual(update)}
      onApplied={vi.fn()}
      lines={{ fromStart: 1, fromEnd: 1 }}
      playMs={playMs}
      onPlayMs={(which, ms) => save().then(() => setPlayMs((p) => ({ ...p, [which]: ms })))}
    />
  );
}

function deferred() {
  let resolve = () => {};
  const promise = new Promise<void>((done) => (resolve = done));
  return { promise, resolve };
}

const sceneA = () => within(screen.getByRole("region", { name: "Scene A · start" }));
const sliderA = () => sceneA().getByRole("slider", { name: "How long “Play and back” plays for scene A" });

beforeEach(() => {
  vi.mocked(commands.mpvShowAt).mockClear();
  vi.mocked(commands.mpvStep).mockClear();
});

describe("VisualSyncMode: “Play … and back” (D106 addendum)", () => {
  // b9b46c0: the slider dropped its value when let go and showed the old one until the save came.
  it("keeps the slider's value until it is saved", async () => {
    const saved = deferred();
    render(<Visual start={{ a: 500, b: 500 }} save={() => saved.promise} />);

    fireEvent.change(sliderA(), { target: { value: "8000" } });
    fireEvent.keyUp(sliderA());
    expect((sliderA() as HTMLInputElement).value).toBe("8000");
    expect(sceneA().getByRole("button", { name: "Play 8 s and back" })).toBeTruthy();

    saved.resolve();
    expect(await sceneA().findByRole("button", { name: "Play 8 s and back" })).toBeTruthy();
    expect((sliderA() as HTMLInputElement).value).toBe("8000");
  });

  it("keeps a newer value moved while the last one is saved", async () => {
    const saved = deferred();
    render(<Visual start={{ a: 500, b: 500 }} save={() => saved.promise} />);

    fireEvent.change(sliderA(), { target: { value: "8000" } });
    fireEvent.keyUp(sliderA());
    fireEvent.change(sliderA(), { target: { value: "3000" } });
    saved.resolve();
    expect(await sceneA().findByRole("button", { name: "Play 3 s and back" })).toBeTruthy();
    expect((sliderA() as HTMLInputElement).value).toBe("3000");
  });

  // b9b46c0: while it played, every control was locked; Pause now stops it where mpv stands.
  // D186: the scene keeps its time there, so Play/Pause/Play no longer drifts away.
  it("turns into Pause, which stops mpv where it stands and keeps the scene's time", async () => {
    const user = userEvent.setup();
    render(<Visual start={{ a: 10_000, b: 500 }} save={() => Promise.resolve()} />);

    await user.click(sceneA().getByRole("button", { name: "Go to line" }));
    await user.click(sceneA().getByRole("button", { name: "+1 s" }));
    for (let i = 0; i < 3; i++) {
      await user.click(await sceneA().findByRole("button", { name: "Play 10 s and back" }));
      expect(vi.mocked(commands.mpvShowAt).mock.lastCall?.[0]).toMatchObject({ atMs: 11_000, paused: false });
      const pause = await sceneA().findByRole("button", { name: "Pause" });
      expect(pause.hasAttribute("disabled")).toBe(false);
      expect(pause.getAttribute("title")).toBe("Stops here; the scene keeps its time, and Play starts there again");
      expect(sceneA().getByRole("button", { name: "Go to line" }).hasAttribute("disabled")).toBe(true);
      await user.click(pause);
      await sceneA().findByRole("button", { name: "Play 10 s and back" });
      expect(vi.mocked(commands.mpvShowAt).mock.lastCall?.[0]).toMatchObject({ atMs: STANDS_AT, paused: true });
    }
    expect(sceneA().getByText("00:00:11,000")).toBeTruthy();
    expect(sceneA().getByText(/\+1\.000 s/)).toBeTruthy();
  });
});

// D186: the steps took mpv's frame as the new time (+1 s showed +1.002, ten −0.1 s made −0.849).
describe("VisualSyncMode: steps", () => {
  it("adds ±1 s and ±0.1 s up exactly from the scene's time", async () => {
    const user = userEvent.setup();
    render(<Visual start={{ a: 500, b: 500 }} save={() => Promise.resolve()} />);

    await user.click(sceneA().getByRole("button", { name: "Go to line" }));
    await user.click(sceneA().getByRole("button", { name: "+1 s" }));
    expect(await sceneA().findByText(/\+1\.000 s/)).toBeTruthy();
    await user.click(sceneA().getByRole("button", { name: "Go to line" }));
    for (let i = 0; i < 10; i++) await user.click(sceneA().getByRole("button", { name: "−0.1 s" }));
    expect(await sceneA().findByText(/−1\.000 s/)).toBeTruthy();
    expect(vi.mocked(commands.mpvShowAt).mock.lastCall?.[0]).toMatchObject({ atMs: 9_000, paused: true });
    expect(commands.mpvStep).not.toHaveBeenCalled();
  });

  it("sets the scene's time while mpv shows its frame, and mpv's place when it stands elsewhere", async () => {
    const user = userEvent.setup();
    render(<Visual start={{ a: 500, b: 500 }} save={() => Promise.resolve()} />);

    // mpv stands at 1:01.234, far from the line at 0:10: its place counts.
    await user.click(sceneA().getByRole("button", { name: "Go to line" }));
    await user.click(sceneA().getByRole("button", { name: "Set A here" }));
    expect(await sceneA().findByText("Set 00:01:01,234")).toBeTruthy();

    // Within a frame of the scene's time: the scene's time counts.
    vi.mocked(commands.mpvPosition).mockResolvedValueOnce({ status: "ok", data: 9_002 });
    await user.click(sceneA().getByRole("button", { name: "Go to line" }));
    await user.click(sceneA().getByRole("button", { name: "−1 s" }));
    await user.click(sceneA().getByRole("button", { name: "Set A here" }));
    expect(await sceneA().findByText("Set 00:00:09,000")).toBeTruthy();
  });
});
