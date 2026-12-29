import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type {
  HistoryState_Serialize,
  LibraryFile_Serialize,
  Proposal_Serialize,
  SubtitleCheck_Serialize,
  Track_Serialize,
  TrackProposal_Serialize,
} from "@/bindings";
import { FileDetails, type FileActions } from "./file-details";

vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  // The line "Remux saves as" asks the backend; its answer does not matter here.
  return { ...actual, commands: { ...actual.commands, savedAs: vi.fn(() => new Promise(() => {})) } };
});

const flags = { default: false, forced: false, enabled: true, hearingImpaired: false, visualImpaired: false, commentary: false, original: false };
function track(id: number, kind: "video" | "audio" | "subtitles", language: string, codec: string): Track_Serialize {
  return {
    id,
    kind,
    codec,
    language,
    languageIetf: null,
    name: null,
    channels: kind === "audio" ? 6 : null,
    flags,
    cues: kind === "subtitles" ? 400 : null,
    cuesEstimated: false,
    number: id + 1,
    external: null,
    frameDurationNs: null,
    audioProfile: null,
  };
}
const unchanged = (value: boolean) => ({ value, reason: null, source: null, manual: false });
const text = (value: string | null) => ({ value, inFile: value, reason: null, source: null, manual: false });
function proposal(t: Track_Serialize, place: number): TrackProposal_Serialize {
  return {
    id: t.id,
    keep: true,
    keepReason: "Kept",
    keepSource: null,
    keepManual: false,
    positionManual: false,
    subtitleKind: t.kind === "subtitles" ? "full" : null,
    subtitleKindReason: null,
    subtitleKindSource: null,
    default: unchanged(false),
    forced: unchanged(false),
    hearingImpaired: unchanged(false),
    commentary: unchanged(false),
    original: unchanged(false),
    enabled: unchanged(true),
    language: text(t.language),
    name: text(t.name),
    codec: t.codec,
    channels: t.channels === 6 ? "5.1" : null,
    changes: { removed: false, position: { inFile: place, proposed: place }, moved: false, language: false, name: false, flags: [] },
    movable: { up: false, down: false },
  };
}
function check(id: number, syncAudio: number): SubtitleCheck_Serialize {
  return { track: id, srt: false, processBlocked: null, saveBlocked: null, cuesBlocked: null, restoreBlocked: null, syncAudio };
}

// English original with German audio: the backend's audio for each subtitle is the one in its language.
const tracks = [
  track(0, "video", "en", "HEVC/H.265/MPEG-H"),
  track(1, "audio", "en", "E-AC-3"),
  track(6, "audio", "de", "E-AC-3"),
  track(12, "subtitles", "en", "Timed Text"),
  track(21, "subtitles", "de", "Timed Text"),
];
const plan = {
  profile: "English original",
  profileIndex: 0,
  profileReason: "",
  originalLanguage: "en",
  originalLanguageReason: "",
  editCount: 0,
  warnings: [],
  unknownLanguages: [],
  maybeOriginal: [],
  quickEdit: { changed: 0, blocker: null },
  tracks: tracks.map((t, i) => proposal(t, i + 1)),
} as unknown as Proposal_Serialize;

const file = {
  path: "E:\\Film.mp4",
  name: "Film.mp4",
  status: { status: "ready", tracks, proposal: plan },
  series: null,
  originalLanguage: null,
  seriesLanguage: null,
  notice: null,
  remuxed: null,
  tmdb: null,
  seriesTmdb: null,
  title: { title: "Film", year: null },
  size: null,
  facts: { needsReview: false, tmdbUncertain: false, original: null, subtitles: [check(12, 1), check(21, 6)] },
} as unknown as LibraryFile_Serialize;

const history = { undo: null, redo: null } as unknown as HistoryState_Serialize;

function renderDetails(work?: Parameters<typeof FileDetails>[0]["work"]) {
  const play = vi.fn();
  const reanalyze = vi.fn();
  const actions = new Proxy({ play, reanalyze } as Partial<FileActions>, {
    get: (target, key: string) => target[key as keyof FileActions] ?? vi.fn(),
  }) as FileActions;
  render(
    <FileDetails
      file={file}
      work={work}
      tmdb={{} as Parameters<typeof FileDetails>[0]["tmdb"]}
      removedCollapsed={false}
      flagStyle="letters"
      animate={false}
      confirmRemoval
      quickLanguages={[]}
      analysing={false}
      actions={actions}
      history={history}
      playBlocked={null}
      subtitleJobs={new Map()}
      reveal={null}
      onRevealed={() => {}}
    />,
  );
  return { play, reanalyze, user: userEvent.setup() };
}

describe("FileDetails: Play with a subtitle", () => {
  it("plays the audio in the subtitle's language", async () => {
    const { play, user } = renderDetails();
    await user.click(screen.getByRole("button", { name: "Play with subtitle track 21 (mpv)" }));
    expect(play).toHaveBeenCalledWith("E:\\Film.mp4", 21, 6);
    await user.click(screen.getByRole("button", { name: "Play with subtitle track 12 (mpv)" }));
    expect(play).toHaveBeenLastCalledWith("E:\\Film.mp4", 12, 1);
  });
});

describe("FileDetails: blocked buttons say why (G5)", () => {
  it("keeps Re-analyse reachable while the file is in a remux and names the reason", async () => {
    const { reanalyze, user } = renderDetails({ state: "running", inPlace: false, record: null } as unknown as Parameters<
      typeof FileDetails
    >[0]["work"]);
    const button = screen.getByRole("button", {
      name: "Re-analyse: not possible. Waits for or is in a remux, Quick-Edit or audio merge",
    });
    expect(button.hasAttribute("disabled")).toBe(false);
    expect(button.getAttribute("aria-disabled")).toBe("true");
    button.focus();
    expect(document.activeElement).toBe(button);
    await user.click(button);
    expect(reanalyze).not.toHaveBeenCalled();
  });

  it("is an ordinary button when nothing blocks it", async () => {
    const { reanalyze, user } = renderDetails();
    await user.click(screen.getByRole("button", { name: "Re-analyse" }));
    expect(reanalyze).toHaveBeenCalledWith("E:\\Film.mp4");
  });
});
