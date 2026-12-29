import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { LibraryFile_Serialize } from "@/bindings";
import { findGroup } from "@/lib/group-view";
import { currentToasts } from "@/lib/toasts";
import { EMPTY_WORK_VIEW, workFrom } from "@/lib/work";
import { GroupView } from "./group-view";

function episode(ep: number, uncertain: boolean): LibraryFile_Serialize {
  const name = `Show S01E0${ep}.mkv`;
  return {
    path: `/tv/${name}`,
    name,
    status: { status: "pending" },
    series: { name: "Show", key: "show", season: 1, episode: ep, lastEpisode: null },
    originalLanguage: null,
    seriesLanguage: null,
    notice: null,
    remuxed: null,
    tmdb: null,
    seriesTmdb: null,
    title: { title: "", year: null },
    size: null,
    facts: {
      needsReview: uncertain,
      tmdbUncertain: uncertain,
      original: { code: "en", reason: "TMDB: Show (1959)", uncertain },
      subtitles: [],
    },
  };
}

function renderSeason(uncertain: boolean, confirm = vi.fn(() => Promise.resolve(null))) {
  const group = findGroup([episode(1, uncertain), episode(2, uncertain)], "season:show:1");
  if (group === null) throw new Error("no group");
  type Props = Parameters<typeof GroupView>[0];
  render(
    <GroupView
      group={group}
      work={workFrom(EMPTY_WORK_VIEW)}
      details={{ tmdb: { confirm }, quickLanguages: [], actions: {} } as unknown as Props["details"]}
      onOpenGroup={vi.fn()}
      onAddSubtitles={vi.fn()}
      onSearchOnline={vi.fn()}
      onQuickEdit={vi.fn()}
      bulk
      onBulkChange={vi.fn()}
      onEditTracks={vi.fn()}
    />,
  );
  return { confirm, user: userEvent.setup() };
}

describe("the head of a season (D222)", () => {
  it("confirms an uncertain TMDB match for the series, without opening an episode", async () => {
    const { confirm, user } = renderSeason(true);
    await user.click(screen.getByRole("button", { name: "Confirm" }));
    expect(confirm).toHaveBeenCalledExactlyOnceWith(["/tv/Show S01E01.mkv"]);
  });

  it("says when the match could not be confirmed", async () => {
    const failing = vi.fn(() => Promise.reject(new Error("The match could not be confirmed")));
    const { user } = renderSeason(true, failing);
    await user.click(screen.getByRole("button", { name: "Confirm" }));
    expect(currentToasts().map((toast) => toast.text)).toContain("The match could not be confirmed");
  });

  it("offers no Confirm for a certain match", () => {
    renderSeason(false);
    expect(screen.queryByRole("button", { name: "Confirm" })).toBeNull();
  });
});
