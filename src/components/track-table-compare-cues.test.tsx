import { fireEvent, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { SubtitleCheck_Serialize, Track_Serialize, TrackProposal_Serialize } from "@/bindings";
import { TrackTable } from "./track-table";

const PGS_REASON = "An image subtitle has no text to show.";
const NO_OTHER = "No other subtitle track of this file can be read to compare with.";

const flags = { default: false, forced: false, enabled: true, hearingImpaired: false, visualImpaired: false, commentary: false, original: false };
function track(id: number, name: string, codec: string): Track_Serialize {
  return {
    id,
    kind: "subtitles",
    codec,
    language: "en",
    languageIetf: null,
    name,
    channels: null,
    flags,
    cues: 400,
    cuesEstimated: false,
    number: id,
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
    subtitleKind: "full",
    subtitleKindReason: null,
    subtitleKindSource: null,
    default: unchanged(false),
    forced: unchanged(false),
    hearingImpaired: unchanged(false),
    commentary: unchanged(false),
    original: unchanged(false),
    enabled: unchanged(true),
    language: text("en"),
    name: text(t.name),
    codec: t.codec,
    channels: null,
    changes: { removed: false, position: { inFile: place, proposed: place }, moved: false, language: false, name: false, flags: [] },
    movable: { up: false, down: false },
  };
}
function check(id: number, cuesBlocked: string | null): SubtitleCheck_Serialize {
  return { track: id, srt: false, processBlocked: null, saveBlocked: cuesBlocked, cuesBlocked, restoreBlocked: null, syncAudio: null };
}

const full = track(14, "Full English", "SubRip/SRT");
const second = track(15, "Full English", "SubRip/SRT");
const image = track(16, "English PGS", "HDMV PGS");

/** The table of a file with these subtitle tracks; the PGS one cannot show cues. */
function renderTable(tracks: Track_Serialize[]) {
  const onViewCues = vi.fn();
  const onCompareCues = vi.fn();
  render(
    <TrackTable
      fileName="S03E01.mkv"
      tracks={tracks}
      proposal={{
        profile: null,
        profileIndex: null,
        profileReason: "",
        originalLanguage: null,
        originalLanguageReason: "",
        editCount: 0,
        warnings: [],
        unknownLanguages: [],
        maybeOriginal: [],
        quickEdit: { changed: 0, blocker: null },
        tracks: tracks.map((t, i) => proposal(t, i + 1)),
      }}
      subtitleChecks={tracks.map((t) => check(t.id, t === image ? PGS_REASON : null))}
      onChange={() => Promise.resolve(null)}
      onRevert={vi.fn()}
      onMove={vi.fn()}
      onExtract={vi.fn()}
      onViewCues={onViewCues}
      onCompareCues={onCompareCues}
    />,
  );
  return { onViewCues, onCompareCues, user: userEvent.setup() };
}

const menuItems = () => screen.getAllByRole("menuitem").map((item) => item.textContent);
const openMenu = (user: ReturnType<typeof userEvent.setup>, id: number) =>
  user.click(screen.getByRole("button", { name: `More for subtitle track ${id}` }));

describe("TrackTable: “Compare cues…” (D159)", () => {
  it("sits right under “View cues…” and opens the comparison for the track", async () => {
    const { onCompareCues, onViewCues, user } = renderTable([full, second, image]);
    await openMenu(user, 14);
    const items = menuItems();
    expect(items.indexOf("Compare cues…")).toBe(items.indexOf("View cues…") + 1);

    await user.click(screen.getByRole("menuitem", { name: "Compare cues…" }));
    expect(onCompareCues).toHaveBeenCalledWith(14);
    expect(onViewCues).not.toHaveBeenCalled();
  });

  it("is blocked at an image subtitle with the reason of “View cues…”", async () => {
    const { user } = renderTable([full, second, image]);
    await openMenu(user, 16);
    const compare = screen.getByRole("menuitem", { name: `Compare cues…: ${PGS_REASON}` });
    expect(compare.getAttribute("aria-disabled")).toBe("true");
    expect(screen.getByRole("menuitem", { name: `View cues…: ${PGS_REASON}` })).toBeTruthy();
  });

  it("is blocked, with its own note, when no other subtitle of the file can be read", async () => {
    const { onCompareCues, user } = renderTable([full, image]);
    await openMenu(user, 14);
    const compare = screen.getByRole("menuitem", { name: `Compare cues…: ${NO_OTHER}` });
    expect(compare.getAttribute("aria-disabled")).toBe("true");
    // The note under the entries, not only the entry's own name for screen readers.
    expect(screen.getByText(NO_OTHER, { selector: "p" })).toBeTruthy();
    expect(screen.getByRole("menuitem", { name: "View cues…" }).getAttribute("aria-disabled")).toBeNull();
    await user.click(compare);
    expect(onCompareCues).not.toHaveBeenCalled();
  });

  it("offers the same on a right-click of the row", () => {
    renderTable([full, second, image]);
    const row = document.querySelector('[data-track-row="14"]');
    if (row === null) throw new Error("No row for track 14");
    fireEvent.contextMenu(row);
    const items = menuItems();
    expect(items.indexOf("Compare cues…")).toBe(items.indexOf("View cues…") + 1);
  });
});

describe("TrackTable: two tracks picked with Ctrl+click (D216)", () => {
  const rowOf = (id: number) => {
    const row = document.querySelector<HTMLElement>(`[data-track-row="${id}"]`);
    if (row === null) throw new Error(`No row for track ${id}`);
    return row;
  };

  it("compares the two picked tracks with each other, from the right-click menu", async () => {
    const { onCompareCues, user } = renderTable([full, second, image]);
    await user.keyboard("{Control>}");
    await user.click(rowOf(14));
    await user.click(rowOf(15));
    await user.keyboard("{/Control}");
    expect(rowOf(14).getAttribute("aria-selected")).toBe("true");
    fireEvent.contextMenu(rowOf(15));
    await user.click(screen.getByRole("menuitem", { name: "Compare cues…" }));
    expect(onCompareCues).toHaveBeenCalledWith(15, 14);
  });

  it("is blocked when the other picked track has no readable cues, and a second Ctrl+click takes a pick back", async () => {
    const { user } = renderTable([full, second, image]);
    await user.keyboard("{Control>}");
    await user.click(rowOf(14));
    await user.click(rowOf(16));
    await user.keyboard("{/Control}");
    fireEvent.contextMenu(rowOf(14));
    expect(screen.getByRole("menuitem", { name: /^Compare cues…: Track 16/ }).getAttribute("aria-disabled")).toBe("true");
    await user.keyboard("{Escape}");
    await user.keyboard("{Control>}");
    await user.click(rowOf(16));
    await user.keyboard("{/Control}");
    expect(rowOf(16).getAttribute("aria-selected")).toBe("false");
  });
});

describe("TrackTable: Esc takes back the picks (D216 addendum)", () => {
  it("clears every pick, but not while a menu is open", async () => {
    const { user } = renderTable([full, second, image]);
    const rowOf = (id: number) => document.querySelector<HTMLElement>(`[data-track-row="${id}"]`)!;
    await user.keyboard("{Control>}");
    await user.click(rowOf(14));
    await user.click(rowOf(15));
    await user.keyboard("{/Control}");
    fireEvent.contextMenu(rowOf(15));
    await user.keyboard("{Escape}");
    // The first Esc closed the menu; the picks stay.
    expect(rowOf(14).getAttribute("aria-selected")).toBe("true");
    await user.keyboard("{Escape}");
    expect(rowOf(14).getAttribute("aria-selected")).toBe("false");
    expect(rowOf(15).getAttribute("aria-selected")).toBe("false");
  });
});
