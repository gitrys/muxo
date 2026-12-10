import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import type { SubdlSubtitle_Serialize } from "@/bindings";
import { SubtitleFlags } from "./subtitle-results";

function subtitle(over: Partial<SubdlSubtitle_Serialize> = {}): SubdlSubtitle_Serialize {
  return {
    releaseName: "Film.2015.1080p",
    archiveName: "film.srt",
    url: "opensubtitles:1",
    language: "EN",
    languageName: "English",
    hearingImpaired: false,
    fullSeason: false,
    season: null,
    episode: null,
    episodeFrom: null,
    episodeEnd: null,
    fps: null,
    author: null,
    releases: [],
    comment: null,
    hints: { forced: null, hearingImpaired: null, noHi: null },
    suggested: { forced: false, hearingImpaired: false },
    fits: false,
    covers: [],
    fitsPaths: [],
    source: "openSubtitles",
    fileId: 1,
    foreignPartsOnly: false,
    moviehashMatch: false,
    machineTranslated: false,
    downloadCount: null,
    ...over,
  };
}

describe("SubtitleFlags for OpenSubtitles (D187)", () => {
  it("shows the service's own HI and Forced filled, with its name", () => {
    render(<SubtitleFlags subtitle={subtitle({ hearingImpaired: true, foreignPartsOnly: true })} />);
    expect(screen.getByText("HI").getAttribute("title")).toBe("OpenSubtitles marks it for the hearing impaired");
    expect(screen.getByText("Forced").getAttribute("title")).toBe("OpenSubtitles marks it as forced (foreign parts only)");
    expect(screen.queryByText("Forced?")).toBeNull();
  });

  it("marks a machine translation", () => {
    render(<SubtitleFlags subtitle={subtitle({ machineTranslated: true })} />);
    expect(screen.getByText("MT").getAttribute("title")).toBe("OpenSubtitles says a machine or an AI translated it");
  });

  it("keeps SubDL's texts and a guessed Forced", () => {
    render(
      <SubtitleFlags
        subtitle={subtitle({ source: "subdl", hearingImpaired: true, hints: { forced: "file", hearingImpaired: null, noHi: null } })}
      />,
    );
    expect(screen.getByText("HI").getAttribute("title")).toBe("SubDL marks it for the hearing impaired");
    expect(screen.getByText("Forced?").getAttribute("title")).toBe("Guessed from SubDL’s archive name");
  });
});
