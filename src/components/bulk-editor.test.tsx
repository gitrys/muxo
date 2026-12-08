import { fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type {
  Decision_Serialize,
  LibraryFile_Serialize,
  SubtitleKind,
  TrackKind,
  TrackProposal_Serialize,
  Track_Serialize,
} from "@/bindings";
import { findGroup, type ShownGroup } from "@/lib/group-view";
import { BulkEditor } from "./bulk-editor";

/** One track of an analysed episode, with what its proposal says. */
type Spec = {
  id: number;
  kind: TrackKind;
  language: string | null;
  codec: string;
  sort?: SubtitleKind;
  enabled?: boolean;
  /** mkvmerge's `default_duration` (D163). */
  frameNs?: number | null;
  /** Why "Save as SRT" cannot take a subtitle (D85), which "without HI" leaves out (D164). */
  saveBlocked?: string | null;
};

const decision = (value: boolean): Decision_Serialize => ({ value, reason: null, source: null, manual: false });

function proposalOf(spec: Spec): TrackProposal_Serialize {
  return {
    id: spec.id,
    keep: true,
    keepReason: "",
    keepSource: null,
    keepManual: false,
    positionManual: false,
    subtitleKind: spec.kind === "subtitles" ? (spec.sort ?? "full") : null,
    subtitleKindReason: null,
    subtitleKindSource: null,
    default: decision(false),
    forced: decision(false),
    hearingImpaired: decision(spec.sort === "sdh"),
    commentary: decision(false),
    original: decision(false),
    enabled: decision(spec.enabled ?? true),
    language: { value: spec.language, inFile: spec.language, reason: null, source: null, manual: false },
    name: { value: null, inFile: null, reason: null, source: null, manual: false },
    codec: spec.codec,
    channels: null,
    changes: { removed: false, position: null, moved: false, language: false, name: false, flags: [] },
    movable: { up: false, down: false },
  };
}

function trackOf(spec: Spec): Track_Serialize {
  return {
    id: spec.id,
    kind: spec.kind,
    codec: spec.codec,
    language: spec.language,
    languageIetf: null,
    name: null,
    channels: null,
    flags: {
      default: false,
      forced: false,
      enabled: spec.enabled ?? true,
      hearingImpaired: false,
      visualImpaired: false,
      commentary: false,
      original: false,
    },
    cues: null,
    cuesEstimated: false,
    number: null,
    external: null,
    frameDurationNs: spec.frameNs ?? null,
    audioProfile: null,
  };
}

const name = (season: number, ep: number) =>
  `Show S${String(season).padStart(2, "0")}E${String(ep).padStart(2, "0")}.mkv`;

/** An analysed episode of "Show" with `specs` as its tracks. */
function episode(season: number, ep: number, specs: Spec[]): LibraryFile_Serialize {
  return {
    path: `/tv/${name(season, ep)}`,
    name: name(season, ep),
    status: {
      status: "ready",
      tracks: specs.map(trackOf),
      proposal: {
        profile: null,
        profileIndex: null,
        profileReason: "",
        originalLanguage: null,
        originalLanguageReason: "",
        editCount: 0,
        warnings: [],
        unknownLanguages: [],
        quickEdit: { changed: 0, blocker: "nothing" },
        tracks: specs.map(proposalOf),
      },
    },
    series: { name: "Show", key: "show", season, episode: ep, lastEpisode: null },
    originalLanguage: null,
    seriesLanguage: null,
    notice: null,
    remuxed: null,
    tmdb: null,
    seriesTmdb: null,
    title: { title: "", year: null },
    size: null,
    facts: {
      needsReview: false,
      tmdbUncertain: false,
      original: null,
      subtitles: specs
        .filter((s) => s.kind === "subtitles")
        .map((s) => ({
          track: s.id,
          srt: false,
          processBlocked: null,
          saveBlocked: s.saveBlocked ?? null,
          cuesBlocked: null,
          restoreBlocked: null,
          syncAudio: null,
        })),
    },
  };
}

const PGS = "Image subtitles cannot be saved as SRT.";
const HEVC = (frameNs: number | null, language: string | null = null): Spec => ({
  id: 0,
  kind: "video",
  language,
  codec: "H.265",
  frameNs,
});
const AUDIO = (language: string): Spec => ({ id: 1, kind: "audio", language, codec: "AAC" });
const SDH = (saveBlocked: string | null = null): Spec => ({
  id: 2,
  kind: "subtitles",
  language: "en",
  codec: saveBlocked === null ? "SubRip/SRT" : "HDMV PGS",
  sort: "sdh",
  saveBlocked,
});

/**
 * Season 1 as at "Home for Christmas" S03 (D157): the Norwegian audio is `no` in E01 and `nb` in
 * E02–E03; E03's video has no frame rate in its container (D163) and its SDH subtitle is an image.
 */
const SEASON = [
  episode(1, 1, [HEVC(41708333), AUDIO("no"), SDH()]),
  episode(1, 2, [HEVC(41708333), AUDIO("nb"), SDH()]),
  episode(1, 3, [HEVC(null), AUDIO("nb"), SDH(PGS)]),
];

/** A series whose video is `und` in S01 and S03 at different rates, `de` in S02 without one. */
const SERIES = [
  episode(1, 1, [HEVC(41708333, "und")]),
  episode(2, 1, [HEVC(null, "de")]),
  episode(3, 1, [HEVC(40000000, "und")]),
];

function group(files: LibraryFile_Serialize[], id: string): ShownGroup {
  const found = findGroup(files, id);
  if (found === null) throw new Error(`no group ${id}`);
  return found;
}

/** The editor as the group view shows it, with spies for what it sends. */
function renderEditor(shown: ShownGroup = group(SEASON, "season:show:1"), withMenu = true) {
  const onEdit = vi.fn();
  const onAddWithoutHi = vi.fn();
  const onHiRules = vi.fn();
  render(
    <BulkEditor
      group={shown}
      onEdit={onEdit}
      onOpenGroup={vi.fn()}
      {...(withMenu ? { onAddWithoutHi, onHiRules } : {})}
    />,
  );
  return { onEdit, onAddWithoutHi, onHiRules, user: userEvent.setup() };
}

/** The label in the Track column of each table row, top to bottom. */
function trackColumn(): string[] {
  return screen
    .getAllByRole("row")
    .slice(1)
    .map((row) => within(row).queryAllByRole("cell")[1]?.textContent ?? "");
}

const path = (season: number, ep: number) => `/tv/${name(season, ep)}`;

beforeEach(() => {
  // The layout is kept in the browser profile; each test starts with the matrix.
  window.localStorage.clear();
});

describe("BulkEditor: the matrix of a season (D128, D157)", () => {
  it("has a row per kind and language and a column per episode", () => {
    renderEditor();
    expect(screen.getAllByRole("columnheader").map((h) => h.textContent)).toEqual(["Keep", "Track", "01", "02", "03"]);
    expect(trackColumn()).toEqual([
      "Video · UNDH.265 · 23.976 fps",
      "Audio · NOAAC",
      "Audio · NBAAC",
      "Subtitles · EN · SDHSubRip/SRT, HDMV PGS",
    ]);
    // `nb` is only in E02 and E03: E01 is dashed.
    expect(screen.getByLabelText(`Audio · NB: not in ${name(1, 1)}`)).toBeTruthy();
    expect(
      screen.getByRole("button", { name: `Audio · NB in ${name(1, 2)}: kept. Click to remove it there` }),
    ).toBeTruthy();
  });
});

describe("BulkEditor: opening a row (D157)", () => {
  it("shows Language, Default, Original and Enabled under an audio row, and hides them again", async () => {
    const { user } = renderEditor();
    const chevron = screen.getByRole("button", { name: "Language and flags of Audio · NB" });
    expect(chevron.getAttribute("aria-expanded")).toBe("false");

    await user.click(chevron);
    expect(chevron.getAttribute("aria-expanded")).toBe("true");
    const rows = trackColumn();
    const at = rows.indexOf("Audio · NBAAC");
    expect(rows.slice(at + 1, at + 5)).toEqual(["Language", "Default", "Original", "Enabled"]);
    expect(
      (screen.getByRole("textbox", { name: "Language of Audio · NB in every episode" }) as HTMLInputElement).value,
    ).toBe("nb");
    expect(screen.getByText("flag on")).toBeTruthy();

    await user.click(chevron);
    expect(chevron.getAttribute("aria-expanded")).toBe("false");
    expect(screen.queryByRole("textbox")).toBeNull();
    expect(trackColumn()).not.toContain("Enabled");
  });

  it("opens by the keyboard: Tab reaches the chevron, Enter opens", async () => {
    const { user } = renderEditor();
    screen.getByRole("button", { name: "Remove Audio · NB in every episode that has it" }).focus();
    await user.tab();
    expect(document.activeElement).toBe(screen.getByRole("button", { name: "Language and flags of Audio · NB" }));
    await user.keyboard("{Enter}");
    expect(screen.getByRole("textbox", { name: "Language of Audio · NB in every episode" })).toBeTruthy();
  });
});

describe("BulkEditor: the language of a row in every episode (D157)", () => {
  async function opened() {
    const editor = renderEditor();
    await editor.user.click(screen.getByRole("button", { name: "Language and flags of Audio · NB" }));
    const input = screen.getByRole("textbox", { name: "Language of Audio · NB in every episode" });
    return { ...editor, input };
  }

  it("sets the typed code on every track of the row with Enter", async () => {
    const { user, input, onEdit } = await opened();
    await user.clear(input);
    await user.type(input, "no{Enter}");
    expect(onEdit).toHaveBeenCalledTimes(1);
    expect(onEdit.mock.lastCall).toEqual([
      [
        { path: path(1, 2), trackId: 1, change: { flag: "language", value: "no" } },
        { path: path(1, 3), trackId: 1, change: { flag: "language", value: "no" } },
      ],
      "Set the language of Audio · NB to no in 2 episodes",
    ]);
  });

  it("puts the row's code back on Esc without sending; Set waits for a change", async () => {
    const { user, input, onEdit } = await opened();
    const set = screen.getByRole("button", { name: "Set" }) as HTMLButtonElement;
    expect(set.disabled).toBe(true);
    await user.type(input, "x");
    expect(set.disabled).toBe(false);
    await user.keyboard("{Escape}");
    expect((input as HTMLInputElement).value).toBe("nb");
    expect(set.disabled).toBe(true);
    expect(onEdit).not.toHaveBeenCalled();
  });

  it("returns every track to the language in its file when emptied and set", async () => {
    const { user, input, onEdit } = await opened();
    await user.clear(input);
    await user.click(screen.getByRole("button", { name: "Set" }));
    expect(onEdit.mock.lastCall).toEqual([
      [
        { path: path(1, 2), trackId: 1, change: { flag: "language", value: null } },
        { path: path(1, 3), trackId: 1, change: { flag: "language", value: null } },
      ],
      "Return the language of Audio · NB to the file's in 2 episodes",
    ]);
  });
});

describe("BulkEditor: Enabled (D157)", () => {
  it("switches Enabled in every episode by the row's button, or in one by its cell", async () => {
    const { user, onEdit } = renderEditor();
    await user.click(screen.getByRole("button", { name: "Language and flags of Audio · NB" }));

    await user.click(screen.getByRole("button", { name: "Clear Enabled on Audio · NB in every episode that has it" }));
    expect(onEdit.mock.lastCall).toEqual([
      [
        { path: path(1, 2), trackId: 1, change: { flag: "enabled", value: false } },
        { path: path(1, 3), trackId: 1, change: { flag: "enabled", value: false } },
      ],
      "Clear Enabled on Audio · NB in 2 episodes",
    ]);

    await user.click(
      screen.getByRole("button", { name: `Enabled of Audio · NB in ${name(1, 3)}: on. Click to switch it off there` }),
    );
    expect(onEdit.mock.lastCall).toEqual([
      [{ path: path(1, 3), trackId: 1, change: { flag: "enabled", value: false } }],
      "Clear Enabled on Audio · NB in 1 episode",
    ]);
    expect(screen.getByLabelText(`Enabled of Audio · NB: not in ${name(1, 1)}`)).toBeTruthy();
  });
});

describe("BulkEditor: the language of a video row (D157 addendum)", () => {
  it("shows the language in the title and opens to Language only; keep stays locked", async () => {
    const { user, onEdit } = renderEditor(group(SERIES, "series:show"));
    expect(trackColumn()).toEqual(["Video · UNDH.265 · 23.976 fps, 25 fps", "Video · DEH.265"]);
    for (const title of ["Video · UND", "Video · DE"]) {
      expect((screen.getByRole("button", { name: `${title} is not changed here` }) as HTMLButtonElement).disabled).toBe(
        true,
      );
    }
    expect(
      (
        screen.getByRole("button", {
          name: "Video · DE in Season 02 (1 of 1 episodes): kept",
        }) as HTMLButtonElement
      ).disabled,
    ).toBe(true);

    await user.click(screen.getByRole("button", { name: "Language of Video · DE" }));
    const rows = trackColumn();
    expect(rows.slice(rows.indexOf("Video · DEH.265") + 1)).toEqual(["Language"]);
    expect(screen.queryByRole("button", { name: /Default on Video/ })).toBeNull();

    await user.type(screen.getByRole("textbox", { name: "Language of Video · DE in every episode" }), "{Backspace}{Backspace}no{Enter}");
    expect(onEdit.mock.lastCall).toEqual([
      [{ path: path(2, 1), trackId: 0, change: { flag: "language", value: "no" } }],
      "Set the language of Video · DE to no in 1 episode",
    ]);

    await user.click(screen.getByRole("button", { name: "Language of Video · UND" }));
    const und = screen.getByRole("textbox", { name: "Language of Video · UND in every episode" });
    await user.clear(und);
    await user.type(und, "no{Enter}");
    expect(onEdit.mock.lastCall).toEqual([
      [
        { path: path(1, 1), trackId: 0, change: { flag: "language", value: "no" } },
        { path: path(3, 1), trackId: 0, change: { flag: "language", value: "no" } },
      ],
      "Set the language of Video · UND to no in 2 episodes",
    ]);
  });
});

describe("BulkEditor: the frame rate of a video row (D163 addendum)", () => {
  it("follows the codec in the matrix and in Compact, without the episode that has none", async () => {
    const { user } = renderEditor();
    expect(screen.getByText("H.265 · 23.976 fps")).toBeTruthy();
    await user.click(screen.getByRole("button", { name: "Compact" }));
    expect(screen.getByRole("button", { name: "Compact" }).getAttribute("aria-pressed")).toBe("true");
    expect(screen.getByText("H.265 · 23.976 fps")).toBeTruthy();
    expect(screen.getAllByText("3 of 3 episodes").length).toBeGreaterThan(0);
  });

  it("lists different rates of a series by comma, and only the codec without any", () => {
    renderEditor(group(SERIES, "series:show"));
    expect(screen.getByText("H.265 · 23.976 fps, 25 fps")).toBeTruthy();
    expect(screen.getByText("H.265")).toBeTruthy();
  });
});

describe("BulkEditor: “Add as track without HI” for every episode (D164)", () => {
  const ADD = "Add as track without HI in 2 episodes";

  it("gives only subtitle rows a menu, and none without the action", () => {
    renderEditor();
    expect(screen.getByRole("button", { name: "More for Subtitles · EN · SDH" })).toBeTruthy();
    expect(screen.queryByRole("button", { name: "More for Audio · NB" })).toBeNull();
    expect(screen.queryByRole("button", { name: "More for Video · UND" })).toBeNull();
  });

  it("has no row menu without the action", () => {
    renderEditor(group(SEASON, "season:show:1"), false);
    expect(screen.queryByRole("button", { name: /^More for/ })).toBeNull();
  });

  it("adds the row's tracks without HI from “⋯” and names what it leaves out", async () => {
    const { user, onAddWithoutHi } = renderEditor();
    await user.click(screen.getByRole("button", { name: "More for Subtitles · EN · SDH" }));
    const menu = screen.getByRole("menu");
    expect(within(menu).getAllByRole("menuitem").map((item) => item.textContent)).toEqual([
      ADD,
      "Rules for “without HI”…",
    ]);
    expect(within(menu).getByText(`1 left out: ${PGS}`)).toBeTruthy();

    await user.click(within(menu).getByRole("menuitem", { name: ADD }));
    expect(onAddWithoutHi).toHaveBeenCalledTimes(1);
    expect(onAddWithoutHi.mock.lastCall).toEqual([
      {
        title: "Subtitles · EN · SDH",
        targets: [
          { path: path(1, 1), trackId: 2 },
          { path: path(1, 2), trackId: 2 },
        ],
        skipped: [{ reason: PGS, count: 1 }],
      },
    ]);
    expect(screen.queryByRole("menu")).toBeNull();
  });

  it("opens the rules of “without HI” from the menu", async () => {
    const { user, onHiRules, onAddWithoutHi } = renderEditor();
    await user.click(screen.getByRole("button", { name: "More for Subtitles · EN · SDH" }));
    await user.click(screen.getByRole("menuitem", { name: "Rules for “without HI”…" }));
    expect(onHiRules).toHaveBeenCalledTimes(1);
    expect(onAddWithoutHi).not.toHaveBeenCalled();
  });

  it("reaches “⋯” by Tab, opens it with Enter and closes it with Esc", async () => {
    const { user } = renderEditor();
    screen.getByRole("button", { name: "Language and flags of Subtitles · EN · SDH" }).focus();
    await user.tab();
    const more = screen.getByRole("button", { name: "More for Subtitles · EN · SDH" });
    expect(document.activeElement).toBe(more);
    await user.keyboard("{Enter}");
    expect(screen.getByRole("menuitem", { name: ADD })).toBeTruthy();
    await user.keyboard("{Escape}");
    expect(screen.queryByRole("menu")).toBeNull();
  });

  it("opens the same entries by a right-click on the row", async () => {
    const { user, onAddWithoutHi } = renderEditor();
    await user.pointer({ keys: "[MouseRight]", target: screen.getByText("Subtitles · EN · SDH") });
    const menu = screen.getByRole("menu");
    expect(within(menu).getAllByRole("menuitem").map((item) => item.textContent)).toEqual([
      ADD,
      "Rules for “without HI”…",
    ]);
    expect(within(menu).getByText(`1 left out: ${PGS}`)).toBeTruthy();
    await user.click(within(menu).getByRole("menuitem", { name: ADD }));
    expect(onAddWithoutHi).toHaveBeenCalledTimes(1);
  });

  it("locks the entry with the reason when every track is an image subtitle", async () => {
    const images = [episode(1, 1, [SDH(PGS)]), episode(1, 2, [SDH(PGS)])];
    const { user, onAddWithoutHi } = renderEditor(group(images, "season:show:1"));
    await user.click(screen.getByRole("button", { name: "More for Subtitles · EN · SDH" }));
    const item = screen.getByRole("menuitem", { name: `Add as track without HI: ${PGS}` });
    expect(item.getAttribute("aria-disabled")).toBe("true");
    expect(item.getAttribute("title")).toBe(PGS);
    expect(within(screen.getByRole("menu")).getByText(PGS)).toBeTruthy();
    await user.click(item);
    expect(onAddWithoutHi).not.toHaveBeenCalled();
  });

  it("leaves a right-click into the language field to the browser's menu", async () => {
    const { user } = renderEditor();
    await user.click(screen.getByRole("button", { name: "Language and flags of Subtitles · EN · SDH" }));
    const input = screen.getByRole("textbox", { name: "Language of Subtitles · EN · SDH in every episode" });
    // `false` would mean a menu of the app took the right-click and kept the browser's shut.
    expect(fireEvent.contextMenu(input)).toBe(true);
    expect(screen.queryByRole("menu")).toBeNull();
  });
});
