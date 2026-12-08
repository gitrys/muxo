import { useState } from "react";
import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { commands, type LanguageNamePreview, type Naming, type Naming_Serialize } from "@/bindings";
import { LanguageInNames, whyOf } from "./language-in-names";

vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  return { ...actual, commands: { ...actual.commands, previewLanguageNames: vi.fn() } };
});

const DEFAULTS: Naming_Serialize = {
  video: "fileName",
  audio: "",
  subtitles: { forced: "", full: "", sdh: "", commentary: "" },
  channels: [],
  videoCodecs: [],
  audioCodecs: [],
  regionsOnlyWhenNeeded: true,
  regionsAlways: [],
};

/** Hears each naming the section changes. */
const onNaming = vi.fn<(naming: Naming_Serialize) => void>();

/** The section as Settings › Track names shows it, keeping what it changes. */
function Section() {
  const [naming, setNaming] = useState(DEFAULTS);
  return (
    <LanguageInNames
      naming={naming}
      defaults={DEFAULTS}
      disabled={false}
      onChange={(part: Partial<Naming>) => {
        const next = { ...naming, ...part } as Naming_Serialize;
        onNaming(next);
        setNaming(next);
      }}
    />
  );
}

const ROWS: LanguageNamePreview[] = [
  { code: "de-CH", name: "German", reason: "regionLeftOut", files: 3, regionKeptIn: 0 },
  { code: "en-US", name: "English", reason: "regionLeftOut", files: 5, regionKeptIn: 2 },
  { code: "zh-Hant", name: "Chinese (Hant)", reason: "noRegion", files: 1, regionKeptIn: 0 },
];

const resetButton = () => screen.queryByRole("button", { name: "Reset Language in names to default" });

beforeEach(() => {
  onNaming.mockClear();
  vi.mocked(commands.previewLanguageNames).mockReset();
  vi.mocked(commands.previewLanguageNames).mockResolvedValue({ status: "ok", data: ROWS });
});

describe("LanguageInNames (D179)", () => {
  it("switches the region off and on, and Reset brings back the default", async () => {
    const user = userEvent.setup();
    render(<Section />);
    const toggle = screen.getByRole("switch", { name: "Region only when needed" });
    expect(toggle.getAttribute("aria-checked")).toBe("true");
    expect(resetButton()).toBeNull();

    await user.click(toggle);
    expect(onNaming.mock.lastCall?.[0].regionsOnlyWhenNeeded).toBe(false);
    expect(toggle.getAttribute("aria-checked")).toBe("false");

    const reset = resetButton();
    expect(reset).not.toBeNull();
    if (reset === null) return;
    await user.click(reset);
    expect(onNaming.mock.lastCall?.[0].regionsOnlyWhenNeeded).toBe(true);
    expect(resetButton()).toBeNull();
  });

  it("adds a language that always shows its region", async () => {
    const user = userEvent.setup();
    render(<Section />);

    await user.type(
      screen.getByRole("textbox", { name: "Add to languages that always show their region, several separated by commas" }),
      "pt-BR{Enter}",
    );
    expect(onNaming.mock.lastCall?.[0].regionsAlways).toEqual(["pt-BR"]);
    expect(screen.getByRole("button", { name: "Remove pt-BR from languages that always show their region" })).toBeTruthy();
  });

  it("asks for the codes of the files only when opened, and shows them with their names", async () => {
    const user = userEvent.setup();
    render(<Section />);
    expect(commands.previewLanguageNames).not.toHaveBeenCalled();

    await user.click(screen.getByRole("button", { name: "Show what is kept" }));
    const table = await screen.findByRole("table", { name: "Language names in your files" });
    const rows = within(table)
      .getAllByRole("row")
      .slice(1)
      .map((row) => within(row).getAllByRole("cell").map((cell) => cell.textContent));
    expect(rows).toEqual([
      ["de-CH", "German", "Region left out", "3"],
      ["en-US", "English", "Region left out; stays in 2 files with another region of it", "5"],
      ["zh-Hant", "Chinese (Hant)", "No region: the script stays", "1"],
    ]);
    expect(screen.getByRole("button", { name: "Hide what is kept" }).getAttribute("aria-expanded")).toBe("true");
  });

  it("says when no file in the list has such a code", async () => {
    vi.mocked(commands.previewLanguageNames).mockResolvedValue({ status: "ok", data: [] });
    const user = userEvent.setup();
    render(<Section />);

    await user.click(screen.getByRole("button", { name: "Show what is kept" }));
    expect(await screen.findByText("No analysed file in the list has a language with a region or script.")).toBeTruthy();
  });

  it("names one file in the singular", () => {
    expect(whyOf({ code: "en-GB", name: "English", reason: "regionLeftOut", files: 1, regionKeptIn: 1 })).toBe(
      "Region left out; stays in 1 file with another region of it",
    );
  });
});
