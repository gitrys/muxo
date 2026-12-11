import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { commands } from "@/bindings";
import { type AssignTarget, AssignSubtitlesDialog } from "./assign-subtitles-dialog";

vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  return { ...actual, commands: { ...actual.commands, matchSubtitles: vi.fn(), episodeCodes: vi.fn() } };
});

const film = "D:\\Films\\Film.mkv";
const busy = "D:\\Films\\Busy.mkv";
const srtFilm = "D:\\Subs\\Film.en.srt";
const srtNoise = "D:\\Subs\\Noise.srt";
const srtPlain = "D:\\Subs\\Plain.srt";
const ass = "D:\\Subs\\Styled.ass";
const subtitles = [srtFilm, srtNoise, srtPlain, ass];

const NO_VIDEO = "— no video (remove HI only)";
const NOT_ADDED = "— not added";

/** The backend's match per subtitle, by path. */
function matching(byPath: Record<string, string>) {
  vi.mocked(commands.matchSubtitles).mockImplementation((paths) =>
    Promise.resolve({ status: "ok", data: paths.map((p) => byPath[p] ?? null) }),
  );
}

beforeEach(() => {
  vi.mocked(commands.matchSubtitles).mockReset();
  vi.mocked(commands.episodeCodes).mockReset();
  vi.mocked(commands.episodeCodes).mockImplementation((names) =>
    Promise.resolve({ status: "ok", data: names.map(() => null) }),
  );
  matching({});
});

function renderDialog(videos: AssignTarget[]) {
  const onAdd = vi.fn();
  const onCancel = vi.fn();
  render(<AssignSubtitlesDialog subtitles={subtitles} videos={videos} onAdd={onAdd} onCancel={onCancel} />);
  return { onAdd, onCancel, user: userEvent.setup() };
}

const picker = (name: string) => screen.getByRole<HTMLSelectElement>("combobox", { name: `Video for ${name}` });
const chosen = (name: string) => picker(name).selectedOptions[0]?.textContent;
const option = (name: string, text: string) =>
  Array.from(picker(name).options).find((o) => o.textContent?.startsWith(text));
const listed = () => screen.findByRole("list", { name: "Subtitles" });

describe("AssignSubtitlesDialog without videos (D116)", () => {
  it("lists the subtitles, SRT without a video, other formats not added", async () => {
    renderDialog([]);
    expect(screen.getByRole("dialog", { name: "Add 4 subtitles to videos" })).toBeTruthy();
    await listed();

    for (const name of ["Film.en.srt", "Noise.srt", "Plain.srt"]) expect(chosen(name)).toBe(NO_VIDEO);
    expect(chosen("Styled.ass")).toBe(NOT_ADDED);
    const assNoVideo = option("Styled.ass", NO_VIDEO);
    expect(assNoVideo?.disabled).toBe(true);
    expect(assNoVideo?.textContent).toBe(`${NO_VIDEO} – SRT only`);
    expect(assNoVideo?.title).toBe("Only SRT subtitles can go without a video.");
    expect(option("Plain.srt", NO_VIDEO)?.disabled).toBe(false);

    expect(screen.getByText("3 of 4 added, 3 without a video")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Add 3 subtitles" })).toBeTruthy();
  });

  it("adds the SRT subtitles without a video only", async () => {
    const { onAdd, user } = renderDialog([]);
    await listed();
    await user.click(screen.getByRole("button", { name: "Add 3 subtitles" }));
    expect(onAdd).toHaveBeenCalledTimes(1);
    expect(onAdd.mock.lastCall).toEqual([[], [srtFilm, srtNoise, srtPlain]]);
  });
});

describe("AssignSubtitlesDialog with videos (D74, D116)", () => {
  const videos: AssignTarget[] = [
    { path: film, name: "Film.mkv", locked: false },
    { path: busy, name: "Busy.mkv", locked: true },
  ];

  it("starts a matched subtitle at its video and the rest without a video", async () => {
    matching({ [srtFilm]: film, [srtNoise]: busy });
    renderDialog(videos);
    await listed();

    expect(chosen("Film.en.srt")).toBe("Film.mkv");
    // Its video is in a remux: it starts as if nothing matched.
    expect(chosen("Noise.srt")).toBe(NO_VIDEO);
    expect(chosen("Plain.srt")).toBe(NO_VIDEO);
    expect(chosen("Styled.ass")).toBe(NOT_ADDED);
    const locked = option("Noise.srt", "Busy.mkv");
    expect(locked?.textContent).toBe("Busy.mkv (being written)");
    expect(locked?.disabled).toBe(true);
    expect(screen.getByText("3 of 4 added, 2 without a video")).toBeTruthy();
  });

  it("“All without video” keeps every SRT subtitle without a video, the others as they are", async () => {
    matching({ [srtFilm]: film });
    const { onAdd, user } = renderDialog(videos);
    await listed();
    await user.selectOptions(picker("Styled.ass"), "Film.mkv");
    expect(screen.getByText("4 of 4 added, 2 without a video")).toBeTruthy();

    await user.click(screen.getByRole("button", { name: "All without video" }));
    expect(chosen("Film.en.srt")).toBe(NO_VIDEO);
    expect(chosen("Styled.ass")).toBe("Film.mkv");
    expect(screen.getByText("4 of 4 added, 3 without a video")).toBeTruthy();

    await user.click(screen.getByRole("button", { name: "Add 4 subtitles" }));
    expect(onAdd.mock.lastCall).toEqual([[{ path: film, files: [ass] }], [srtFilm, srtNoise, srtPlain]]);
  });

  it("drops the count of subtitles without a video once none is left", async () => {
    matching({ [srtFilm]: film });
    const { onAdd, user } = renderDialog(videos);
    await listed();
    await user.selectOptions(picker("Noise.srt"), NOT_ADDED);
    await user.selectOptions(picker("Plain.srt"), NOT_ADDED);
    expect(screen.getByText("1 of 4 added")).toBeTruthy();
    await user.click(screen.getByRole("button", { name: "Add 1 subtitle" }));
    expect(onAdd.mock.lastCall).toEqual([[{ path: film, files: [srtFilm] }], []]);
  });

  it("closes on Escape and on Cancel without adding", async () => {
    const { onAdd, onCancel, user } = renderDialog(videos);
    await listed();
    await user.keyboard("{Escape}");
    expect(onCancel).toHaveBeenCalledTimes(1);
    await user.click(screen.getByRole("button", { name: "Cancel" }));
    expect(onCancel).toHaveBeenCalledTimes(2);
    expect(onAdd).not.toHaveBeenCalled();
  });
});

describe("AssignSubtitlesDialog: a click beside it (G18, D212)", () => {
  it("stays open, so the choices are not lost", async () => {
    const { onCancel, user } = renderDialog([]);
    await listed();
    const overlay = document.querySelector("[data-slot='dialog-overlay']");
    if (overlay === null) throw new Error("No overlay");
    await user.pointer({ keys: "[MouseLeft]", target: overlay });
    expect(onCancel).not.toHaveBeenCalled();
    expect(screen.getByRole("dialog")).toBeTruthy();
  });
});
