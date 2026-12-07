import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { commands, type LayoutCheck_Serialize, type LibraryFile_Serialize } from "@/bindings";
import { ApplyEditsDialog } from "./apply-edits-dialog";

vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  return { ...actual, commands: { ...actual.commands, sameTracks: vi.fn() } };
});

/** A file as the dialog reads it: path, name, season and the count of its own changes. */
function file(name: string, episode: number | null, editCount = 0): LibraryFile_Serialize {
  return {
    path: `D:\\${name}`,
    name,
    status: { status: "ready", tracks: [], proposal: { editCount } },
    series: episode === null ? null : { name: "Show", key: "show", season: 1, episode, lastEpisode: null },
  } as unknown as LibraryFile_Serialize;
}

const source = file("Show.S01E01.mkv", 1, 3);
const ownChanges = file("Show.S01E02.mkv", 2, 2);
const inRemux = file("Show.S01E03.mkv", 3);
const plain = file("Show.S01E04.mkv", 4);
const film = file("Film.mkv", null);
const files = [source, ownChanges, inRemux, plain, film];

// The backend compares the tracks (D62); the dialog only shows its answer.
const checks: LayoutCheck_Serialize[] = [
  { path: ownChanges.path, difference: null },
  { path: inRemux.path, difference: null },
  { path: plain.path, difference: null },
  { path: film.path, difference: "2 audio tracks instead of 3" },
];

const sameTracks = vi.mocked(commands.sameTracks);

beforeEach(() => {
  sameTracks.mockReset();
  sameTracks.mockResolvedValue({ status: "ok", data: checks });
});

function renderDialog() {
  const onApply = vi.fn();
  const onCancel = vi.fn();
  const user = userEvent.setup();
  render(
    <ApplyEditsDialog
      source={source}
      files={files}
      isLocked={(f) => f.path === inRemux.path}
      onApply={onApply}
      onCancel={onCancel}
    />,
  );
  return { onApply, onCancel, user };
}

const box = (name: RegExp) => screen.getByRole("checkbox", { name });
const applyButton = () => screen.getByRole("button", { name: /^Apply to \d+ files?$/ });

describe("ApplyEditsDialog (D62)", () => {
  it("names the count of changes and compares the tracks of this file", async () => {
    renderDialog();
    expect(screen.getByRole("dialog", { name: "Apply 3 changes to files with the same tracks" })).toBeTruthy();
    expect(screen.getByText("Comparing the tracks…").getAttribute("role")).toBe("status");
    expect(sameTracks.mock.lastCall).toEqual([source.path]);
    // The name of the video track and added subtitles stay with this file.
    expect(screen.getByText(/The name of the video track and changes to added\s+subtitles stay with this file\./)).toBeTruthy();
    await screen.findByRole("region", { name: "Show · Season 01" });
  });

  it("offers the season's episodes, all chosen, and warns where it replaces changes", async () => {
    renderDialog();
    const season = await screen.findByRole("region", { name: "Show · Season 01" });
    expect(within(season).getAllByRole("checkbox")).toHaveLength(3);
    expect((box(/Show\.S01E02\.mkv/) as HTMLInputElement).checked).toBe(true);
    expect((box(/Show\.S01E04\.mkv/) as HTMLInputElement).checked).toBe(true);
    expect(box(/Show\.S01E02\.mkv/).closest("label")?.textContent).toContain("replaces 2 changes made there");
    expect(box(/Show\.S01E04\.mkv/).closest("label")?.textContent).not.toContain("replaces");
    expect(screen.getByText("2 of 2 chosen")).toBeTruthy();
    expect(applyButton().textContent).toBe("Apply to 2 files");
  });

  it("shows a file in a remux but does not let it be chosen", async () => {
    const { user } = renderDialog();
    await screen.findByRole("region", { name: "Show · Season 01" });
    const locked = box(/Show\.S01E03\.mkv/) as HTMLInputElement;
    expect(locked.disabled).toBe(true);
    expect(locked.checked).toBe(false);
    expect(locked.closest("label")?.textContent).toContain("Being written");
    // Select none, then all: it stays out.
    await user.click(screen.getByRole("button", { name: "Select none" }));
    await user.click(screen.getByRole("button", { name: "Select all" }));
    expect(locked.checked).toBe(false);
    expect(screen.getByText("2 of 2 chosen")).toBeTruthy();
  });

  it("lists the files with other tracks collapsed, with the backend's reason", async () => {
    renderDialog();
    const summary = await screen.findByText("Different tracks (1)");
    const details = summary.closest("details");
    expect(details?.open).toBe(false);
    const row = within(details ?? document.body).getByText("Film.mkv").closest("li");
    expect(row?.textContent).toContain("2 audio tracks instead of 3");
    expect(screen.queryByRole("checkbox", { name: /Film\.mkv/ })).toBeNull();
  });

  it("applies to the chosen files only", async () => {
    const { onApply, user } = renderDialog();
    await screen.findByRole("region", { name: "Show · Season 01" });
    await user.click(box(/Show\.S01E02\.mkv/));
    expect(screen.getByText("1 of 2 chosen")).toBeTruthy();
    await user.click(screen.getByRole("button", { name: "Apply to 1 file" }));
    expect(onApply).toHaveBeenCalledTimes(1);
    expect(onApply.mock.lastCall).toEqual([[plain.path]]);
  });

  it("applies to every chosen file at once", async () => {
    const { onApply, user } = renderDialog();
    await screen.findByRole("region", { name: "Show · Season 01" });
    await user.click(applyButton());
    expect(onApply.mock.lastCall).toEqual([[ownChanges.path, plain.path]]);
  });

  it("cannot apply with nothing chosen", async () => {
    const { onApply, user } = renderDialog();
    await screen.findByRole("region", { name: "Show · Season 01" });
    await user.click(screen.getByRole("button", { name: "Select none" }));
    expect(screen.getByText("0 of 2 chosen")).toBeTruthy();
    const apply = applyButton() as HTMLButtonElement;
    expect(apply.disabled).toBe(true);
    await user.click(apply);
    expect(onApply).not.toHaveBeenCalled();
  });

  it("changes nothing on Cancel or Escape", async () => {
    const { onApply, onCancel, user } = renderDialog();
    await screen.findByRole("region", { name: "Show · Season 01" });
    await user.click(screen.getByRole("button", { name: "Cancel" }));
    expect(onCancel).toHaveBeenCalledTimes(1);
    await user.keyboard("{Escape}");
    expect(onCancel).toHaveBeenCalledTimes(2);
    expect(onApply).not.toHaveBeenCalled();
  });

  it("says so when no other file has the same tracks", async () => {
    sameTracks.mockResolvedValueOnce({ status: "ok", data: [{ path: film.path, difference: "Not analysed yet" }] });
    renderDialog();
    expect(await screen.findByText("No other file in the list has the same tracks.")).toBeTruthy();
    expect((applyButton() as HTMLButtonElement).disabled).toBe(true);
  });

  it("shows the backend's refusal and offers nothing to apply", async () => {
    sameTracks.mockResolvedValueOnce({ status: "error", error: { kind: "internal", message: "The file is no longer in the list." } });
    renderDialog();
    expect((await screen.findByRole("alert")).textContent).toBe("The file is no longer in the list.");
    expect(screen.queryByRole("checkbox")).toBeNull();
    expect((applyButton() as HTMLButtonElement).disabled).toBe(true);
  });
});
