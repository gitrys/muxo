import { useEffect, useState } from "react";
import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { LanguageMapping, RuleSet_Serialize } from "@/bindings";
import { pageChanged } from "@/lib/rule-draft";
import { LanguageMappingEditor } from "./language-mapping-editor";

/** The default rows (D158 addendum): one per language, its codes on the right. */
const DEFAULT_MAPPINGS: LanguageMapping[] = [
  { language: "no", codes: ["nb", "nn"] },
  { language: "he", codes: ["iw"] },
  { language: "id", codes: ["in"] },
  { language: "yi", codes: ["ji"] },
];

function rules(languageMappings: LanguageMapping[] = DEFAULT_MAPPINGS): RuleSet_Serialize {
  return {
    profiles: [],
    unlisted: "remove",
    keywords: { forced: [], sdh: [], commentary: [] },
    forcedByCues: { enabled: true, maxPercent: 20, minReference: 100 },
    naming: {
      video: "fileName",
      audio: "",
      subtitles: { forced: "", full: "", sdh: "", commentary: "" },
      channels: [],
      videoCodecs: [],
      audioCodecs: [],
      regionsOnlyWhenNeeded: true,
      regionsAlways: [],
    },
    languageCorrections: [],
    languageMappings,
    subtitleDuplicates: { dubKeywords: [], formats: [] },
    audioFormats: [],
  };
}

/** Hears each draft the page keeps. */
const onDraft = vi.fn<(draft: RuleSet_Serialize) => void>();
/** The page's draft after the last change. */
function draft(): RuleSet_Serialize {
  const last = onDraft.mock.lastCall;
  if (last === undefined) throw new Error("no draft yet");
  return last[0];
}

/** The editor as Settings › Language correction shows it, keeping what it changes. */
function Editor({ start = DEFAULT_MAPPINGS, disabled = false }: { start?: LanguageMapping[]; disabled?: boolean }) {
  const [shown, setShown] = useState(() => rules(start));
  useEffect(() => onDraft(shown), [shown]);
  return (
    <LanguageMappingEditor
      rules={shown}
      defaults={rules()}
      disabled={disabled}
      onChange={(update) => setShown(update)}
    />
  );
}

const row = (n: number) => `same language ${n}`;
const codesOf = (n: number) => `codes that count as the language of ${row(n)}`;

/** Each row as "language: code, code", in screen order. */
function shownRows(): string[] {
  return screen.getAllByRole("listitem").map((item) => {
    const language = within(item).getByRole<HTMLInputElement>("textbox", { name: /^Language of / }).value;
    const codes = within(item)
      .queryAllByRole("button", { name: /^Remove .+ from codes/ })
      .map((button) => /^Remove (.+) from codes/.exec(button.getAttribute("aria-label") ?? "")?.[1]);
    return `${language}: ${codes.join(", ")}`;
  });
}

const resetButton = () => screen.queryByRole("button", { name: "Reset Same language to default" });

beforeEach(() => {
  onDraft.mockClear();
});

describe("LanguageMappingEditor (D158)", () => {
  it("shows one row per language with its codes as chips, and no Reset at the defaults", () => {
    render(<Editor />);

    expect(screen.getByRole("heading", { name: "Same language" })).toBeTruthy();
    expect(shownRows()).toEqual(["no: nb, nn", "he: iw", "id: in", "yi: ji"]);
    expect(resetButton()).toBeNull();
  });

  it("adds and removes a code: the page has unsaved changes and Reset brings back the default rows", async () => {
    const user = userEvent.setup();
    render(<Editor />);
    const saved = draft();

    await user.type(screen.getByRole("textbox", { name: `Add to ${codesOf(1)}, several separated by commas` }), "nob{Enter}");
    expect(shownRows()[0]).toBe("no: nb, nn, nob");
    await user.click(screen.getByRole("button", { name: `Remove nn from ${codesOf(1)}` }));
    expect(shownRows()[0]).toBe("no: nb, nob");
    expect(draft().languageMappings[0]).toEqual({ language: "no", codes: ["nb", "nob"] });
    // What marks the page as changed (D26).
    expect(pageChanged("language-correction", draft(), saved)).toBe(true);

    const reset = resetButton();
    expect(reset).not.toBeNull();
    if (reset === null) return;
    await user.click(reset);
    expect(shownRows()).toEqual(["no: nb, nn", "he: iw", "id: in", "yi: ji"]);
    expect(pageChanged("language-correction", draft(), saved)).toBe(false);
    expect(resetButton()).toBeNull();
  });

  it("adds a row, takes its language and codes, moves it up and removes it", async () => {
    const user = userEvent.setup();
    render(<Editor />);

    await user.click(screen.getByRole("button", { name: "Add row" }));
    expect(shownRows()).toHaveLength(5);
    expect(within(screen.getAllByRole("listitem")[4]).getByText("No codes: changes nothing")).toBeTruthy();

    await user.type(screen.getByRole("textbox", { name: `Language of ${row(5)}` }), "sr");
    await user.type(screen.getByRole("textbox", { name: `Add to ${codesOf(5)}, several separated by commas` }), "sh{Enter}");
    expect(shownRows()[4]).toBe("sr: sh");
    expect(resetButton()).not.toBeNull();

    await user.click(screen.getByRole("button", { name: `Move ${row(5)} up` }));
    expect(shownRows()).toEqual(["no: nb, nn", "he: iw", "id: in", "sr: sh", "yi: ji"]);

    await user.click(screen.getByRole("button", { name: `Remove ${row(4)}` }));
    expect(shownRows()).toEqual(["no: nb, nn", "he: iw", "id: in", "yi: ji"]);
    expect(resetButton()).toBeNull();
  });

  it("says that codes stay as they are without rows", () => {
    render(<Editor start={[]} />);

    expect(screen.queryAllByRole("listitem")).toHaveLength(0);
    expect(screen.getByText("No rows: every code stays as the file gives it.")).toBeTruthy();
    expect(resetButton()).not.toBeNull();
  });

  it("changes nothing while the rules are being saved", () => {
    render(<Editor disabled />);

    expect(screen.getByRole<HTMLButtonElement>("button", { name: "Add row" }).disabled).toBe(true);
    expect(screen.getByRole<HTMLInputElement>("textbox", { name: `Language of ${row(1)}` }).disabled).toBe(true);
    expect(screen.getByRole<HTMLButtonElement>("button", { name: `Remove nb from ${codesOf(1)}` }).disabled).toBe(true);
    expect(screen.getByRole<HTMLButtonElement>("button", { name: `Remove ${row(1)}` }).disabled).toBe(true);
  });
});
