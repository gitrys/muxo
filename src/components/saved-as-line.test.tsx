import { render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { commands, type LibraryFile_Serialize, type SavedAs } from "@/bindings";
import { forgetSavedAs, SavedAsLine } from "./saved-as-line";

vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  return { ...actual, commands: { ...actual.commands, savedAs: vi.fn() } };
});

const savedAs = vi.mocked(commands.savedAs);

const file = {
  path: "D:\\Film.mkv",
  name: "Film.mkv",
  series: null,
  tmdb: null,
  seriesTmdb: null,
  remuxed: null,
} as unknown as LibraryFile_Serialize;

function answer(fileName: string): SavedAs {
  return { fileName, renamed: true, reasons: [] };
}

/** An answer that is not there yet. */
function pending() {
  return new Promise<never>(() => {});
}

beforeEach(() => {
  forgetSavedAs();
  savedAs.mockReset();
});

describe("SavedAsLine", () => {
  it("holds its line before the name is known", async () => {
    let give: (savedAs: SavedAs) => void = () => {};
    savedAs.mockReturnValue(
      new Promise((resolve) => {
        give = (data) => resolve({ status: "ok", data });
      }),
    );
    render(<SavedAsLine file={file} />);
    // The line is there at once, so the tracks below do not move down when the name comes.
    expect(screen.getByText("Remux saves as")).toBeTruthy();
    expect(screen.getByText("…")).toBeTruthy();
    give(answer("Film (2020).mkv"));
    expect(await screen.findByText("Film (2020).mkv")).toBeTruthy();
    expect(screen.queryByText("…")).toBeNull();
  });

  it("shows the known name at once when shown anew", async () => {
    savedAs.mockResolvedValueOnce({ status: "ok", data: answer("Film (2020).mkv") });
    const first = render(<SavedAsLine file={file} />);
    await screen.findByText("Film (2020).mkv");
    first.unmount();

    // Back from Subtitles or Settings: the details are new, the name is not asked for in vain.
    savedAs.mockReturnValue(pending());
    render(<SavedAsLine file={file} />);
    expect(screen.getByText("Film (2020).mkv")).toBeTruthy();
    expect(savedAs).toHaveBeenCalledTimes(2);
  });

  it("replaces a known name with the new answer", async () => {
    savedAs.mockResolvedValueOnce({ status: "ok", data: answer("Film (2020).mkv") });
    const first = render(<SavedAsLine file={file} />);
    await screen.findByText("Film (2020).mkv");
    first.unmount();

    // The file name template changed in Settings: the key is the same, the answer is not.
    savedAs.mockResolvedValueOnce({ status: "ok", data: answer("Film.2020.mkv") });
    render(<SavedAsLine file={file} />);
    expect(await screen.findByText("Film.2020.mkv")).toBeTruthy();
    expect(screen.queryByText("Film (2020).mkv")).toBeNull();
  });
});
