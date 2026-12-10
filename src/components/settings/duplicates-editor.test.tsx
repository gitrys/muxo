import { useEffect, useState } from "react";
import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { RuleSet_Serialize, SeenValue } from "@/bindings";
import { DuplicatesEditor } from "./duplicates-editor";

const seen: SeenValue[] = [
  { kind: "codec", trackKind: "audio", value: "FLAC", files: 2 },
  { kind: "codec", trackKind: "audio", value: "WavPack", files: 1 },
  { kind: "codec", trackKind: "subtitles", value: "WebVTT", files: 3 },
];

vi.mock("@/hooks/use-seen-values", () => ({
  useSeenValues: () => ({ values: seen, error: null, forget: () => undefined }),
}));

const DEFAULT_FORMATS = ["TrueHD Atmos", "FLAC", "E-AC-3", "AC-3"];

function rules(audioFormats: string[] = DEFAULT_FORMATS): RuleSet_Serialize {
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
    languageMappings: [],
    subtitleDuplicates: { dubKeywords: [], formats: [] },
    audioFormats,
  };
}

/** Hears each draft the page keeps. */
const onDraft = vi.fn<(draft: RuleSet_Serialize) => void>();
function formats(): string[] {
  const last = onDraft.mock.lastCall;
  if (last === undefined) throw new Error("no draft yet");
  return last[0].audioFormats ?? [];
}

/** The editor as Settings › Duplicates and dubs shows it, keeping what it changes. */
function Editor({ start = DEFAULT_FORMATS }: { start?: string[] }) {
  const [shown, setShown] = useState(() => rules(start));
  useEffect(() => onDraft(shown), [shown]);
  return <DuplicatesEditor rules={shown} defaults={rules()} disabled={false} onChange={(update) => setShown(update)} />;
}

const audioTable = () => screen.getByRole("table", { name: "Audio formats" });

beforeEach(() => {
  onDraft.mockClear();
});

describe("DuplicatesEditor: Audio formats (D184)", () => {
  it("shows the formats with their rank, best first", () => {
    render(<Editor />);
    const shown = within(audioTable())
      .getAllByRole<HTMLInputElement>("textbox")
      .map((field) => field.value);
    expect(shown).toEqual(DEFAULT_FORMATS);
    expect(within(audioTable()).getByText("1.")).toBeTruthy();
  });

  it("moves a format up and down, removes one and adds one", async () => {
    const user = userEvent.setup();
    render(<Editor />);
    await user.click(screen.getByRole("button", { name: "Move row 4 of Audio formats up" }));
    expect(formats()).toEqual(["TrueHD Atmos", "FLAC", "AC-3", "E-AC-3"]);
    await user.click(screen.getByRole("button", { name: "Move row 1 of Audio formats down" }));
    expect(formats()).toEqual(["FLAC", "TrueHD Atmos", "AC-3", "E-AC-3"]);
    await user.click(screen.getByRole("button", { name: "Remove row 2 of Audio formats" }));
    expect(formats()).toEqual(["FLAC", "AC-3", "E-AC-3"]);
    await user.click(screen.getAllByRole("button", { name: "Add format" })[1]);
    await user.type(screen.getByRole("textbox", { name: "Format of row 4" }), "DTS");
    expect(formats()).toEqual(["FLAC", "AC-3", "E-AC-3", "DTS"]);
  });

  it("resets the list to the default order", async () => {
    const user = userEvent.setup();
    render(<Editor start={["AC-3", "E-AC-3"]} />);
    await user.click(screen.getByRole("button", { name: "Reset Audio formats to default" }));
    expect(formats()).toEqual(DEFAULT_FORMATS);
    expect(screen.queryByRole("button", { name: "Reset Audio formats to default" })).toBeNull();
  });

  it("offers audio codecs seen but not ranked, and adds one at the end", async () => {
    const user = userEvent.setup();
    render(<Editor />);
    const notRanked = screen.getByRole("region", { name: "Seen, not ranked" });
    expect(notRanked.textContent).toContain("WavPack");
    // FLAC is ranked; WebVTT is a subtitle codec.
    expect(notRanked.textContent).not.toContain("FLAC");
    expect(notRanked.textContent).not.toContain("WebVTT");
    await user.click(screen.getByRole("button", { name: "Add a row for WavPack · audio" }));
    expect(formats()).toEqual([...DEFAULT_FORMATS, "WavPack"]);
  });
});
