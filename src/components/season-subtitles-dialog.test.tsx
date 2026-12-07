import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { commands, type EpisodeMatch_Serialize } from "@/bindings";
import type { Season } from "@/lib/season-subtitles";
import { SeasonSubtitlesDialog } from "./season-subtitles-dialog";

vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  return { ...actual, commands: { ...actual.commands, matchEpisodes: vi.fn() } };
});

// E02-E03 is a double episode; E04 waits for a remux and takes no subtitle.
const season: Season = {
  id: "season:show:1",
  title: "Show · Season 1",
  episodes: [
    { path: "D:\\Show\\Show.S01E01.mkv", label: "S01E01 · Show.S01E01.mkv", locked: false },
    { path: "D:\\Show\\Show.S01E02-E03.mkv", label: "S01E02-E03 · Show.S01E02-E03.mkv", locked: false },
    { path: "D:\\Show\\Show.S01E04.mkv", label: "S01E04 · Show.S01E04.mkv", locked: true },
  ],
};
const subtitles = [
  "D:\\Subs\\Show.S01E01.en.srt",
  "D:\\Subs\\Show.S01E03.en.srt",
  "D:\\Subs\\Show.S01E04.en.srt",
  "D:\\Subs\\Readme.srt",
];
// As the backend answers: the episode each name names (the double episode for E03), the code's place.
const matches: EpisodeMatch_Serialize[] = [
  { episode: 0, code: { start: 5, end: 11 } },
  { episode: 1, code: { start: 5, end: 11 } },
  { episode: 2, code: { start: 5, end: 11 } },
  { episode: null, code: null },
];

beforeEach(() => {
  vi.mocked(commands.matchEpisodes).mockReset();
  vi.mocked(commands.matchEpisodes).mockResolvedValue({ status: "ok", data: matches });
});

function renderDialog() {
  const onAdd = vi.fn();
  const onCancel = vi.fn();
  render(<SeasonSubtitlesDialog season={season} subtitles={subtitles} onAdd={onAdd} onCancel={onCancel} />);
  return { onAdd, onCancel, user: userEvent.setup() };
}

const picker = (name: string) => screen.getByRole<HTMLSelectElement>("combobox", { name: `Episode for ${name}` });
const chosen = (name: string) => picker(name).selectedOptions[0]?.textContent;

describe("SeasonSubtitlesDialog (D60)", () => {
  it("starts each subtitle at the episode its name names, one without a match not added", async () => {
    renderDialog();
    expect(screen.getByRole("dialog", { name: "Add subtitles to Show · Season 1" })).toBeTruthy();
    await screen.findByRole("list", { name: "Subtitles" });

    expect(commands.matchEpisodes).toHaveBeenCalledWith(subtitles, season.episodes.map((e) => e.path));
    expect(chosen("Show.S01E01.en.srt")).toBe("S01E01 · Show.S01E01.mkv");
    expect(chosen("Show.S01E03.en.srt")).toBe("S01E02-E03 · Show.S01E02-E03.mkv");
    expect(chosen("Readme.srt")).toBe("— not added");
    expect(screen.getByText("2 of 4 assigned")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Add 2 subtitles" })).toBeTruthy();
  });

  it("marks the episode code in each name", async () => {
    renderDialog();
    await screen.findByRole("list", { name: "Subtitles" });
    // The code is its own element inside the name, the rest of the name around it.
    const code = screen.getAllByText("S01E01").find((el) => el.closest("li") !== null);
    expect(code?.parentElement?.textContent).toBe("Show.S01E01.en.srt");
  });

  it("never starts a subtitle at an episode in a remux, and offers that episode locked", async () => {
    renderDialog();
    await screen.findByRole("list", { name: "Subtitles" });
    expect(chosen("Show.S01E04.en.srt")).toBe("— not added");
    const locked = Array.from(picker("Show.S01E04.en.srt").options).find((o) => o.value === "2");
    expect(locked?.textContent).toBe("S01E04 · Show.S01E04.mkv (being written)");
    expect(locked?.disabled).toBe(true);
  });

  it("adds what the user chose, several subtitles to one episode in episode order", async () => {
    const { onAdd, user } = renderDialog();
    await screen.findByRole("list", { name: "Subtitles" });

    await user.selectOptions(picker("Readme.srt"), "S01E02-E03 · Show.S01E02-E03.mkv");
    await user.selectOptions(picker("Show.S01E01.en.srt"), "— not added");
    expect(screen.getByText("2 of 4 assigned")).toBeTruthy();
    await user.selectOptions(picker("Show.S01E01.en.srt"), "S01E01 · Show.S01E01.mkv");
    expect(screen.getByText("3 of 4 assigned")).toBeTruthy();

    await user.click(screen.getByRole("button", { name: "Add 3 subtitles" }));
    expect(onAdd).toHaveBeenCalledTimes(1);
    expect(onAdd.mock.lastCall?.[0]).toEqual([
      { path: "D:\\Show\\Show.S01E01.mkv", files: ["D:\\Subs\\Show.S01E01.en.srt"] },
      { path: "D:\\Show\\Show.S01E02-E03.mkv", files: ["D:\\Subs\\Show.S01E03.en.srt", "D:\\Subs\\Readme.srt"] },
    ]);
  });

  it("names one subtitle in the singular and adds nothing when none is assigned", async () => {
    const { onAdd, user } = renderDialog();
    await screen.findByRole("list", { name: "Subtitles" });
    await user.selectOptions(picker("Show.S01E03.en.srt"), "— not added");
    expect(screen.getByRole("button", { name: "Add 1 subtitle" })).toBeTruthy();
    await user.selectOptions(picker("Show.S01E01.en.srt"), "— not added");
    const add = screen.getByRole("button", { name: "Add 0 subtitles" });
    expect(add.hasAttribute("disabled")).toBe(true);
    await user.click(add);
    expect(onAdd).not.toHaveBeenCalled();
  });

  it("leaves every subtitle out when the backend cannot match", async () => {
    vi.mocked(commands.matchEpisodes).mockResolvedValue({ status: "error", error: { kind: "internal", message: "No." } });
    renderDialog();
    await screen.findByRole("list", { name: "Subtitles" });
    for (const name of ["Show.S01E01.en.srt", "Show.S01E03.en.srt", "Show.S01E04.en.srt", "Readme.srt"])
      expect(chosen(name)).toBe("— not added");
    expect(screen.getByText("0 of 4 assigned")).toBeTruthy();
  });

  it("closes on Escape and on Cancel without adding", async () => {
    const { onAdd, onCancel, user } = renderDialog();
    await screen.findByRole("list", { name: "Subtitles" });
    await user.keyboard("{Escape}");
    expect(onCancel).toHaveBeenCalledTimes(1);
    await user.click(screen.getByRole("button", { name: "Cancel" }));
    expect(onCancel).toHaveBeenCalledTimes(2);
    expect(onAdd).not.toHaveBeenCalled();
  });
});
