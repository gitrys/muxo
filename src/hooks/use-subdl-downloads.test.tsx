import { act, renderHook } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { commands, type SubdlFile_Serialize, type SubdlSubtitle_Serialize } from "@/bindings";
import { useSubdlDownloads } from "./use-subdl-downloads";

vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  return {
    ...actual,
    commands: {
      ...actual.commands,
      subdlDownload: vi.fn(),
      opensubtitlesDownload: vi.fn(),
      subsourceDownload: vi.fn(),
      jimakuDownload: vi.fn(),
      subdlTake: vi.fn(),
    },
  };
});

vi.mock("@/lib/toasts", () => ({ showToast: vi.fn() }));

const ok = <T,>(data: T) => ({ status: "ok" as const, data });

const FILE = { path: "/v/Film.mkv", name: "Film.mkv" } as SubdlFile_Serialize;

function subtitle(over: Partial<SubdlSubtitle_Serialize>): SubdlSubtitle_Serialize {
  return {
    releaseName: "Film.2015",
    archiveName: "Film.en.srt",
    url: "opensubtitles:7",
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
    suggested: { forced: true, hearingImpaired: false },
    fits: true,
    covers: [],
    fitsPaths: [],
    source: "openSubtitles",
    fileId: 7,
    foreignPartsOnly: true,
    moviehashMatch: false,
    machineTranslated: false,
    downloadCount: null,
    ...over,
  };
}

describe("downloads from either service (D187)", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    const downloaded = ok({ entries: [{ name: "Film.en.srt", size: 10 }], suggested: "Film.en.srt", downloaded: true });
    vi.mocked(commands.opensubtitlesDownload).mockResolvedValue(downloaded);
    vi.mocked(commands.subdlDownload).mockResolvedValue(downloaded);
    vi.mocked(commands.subsourceDownload).mockResolvedValue(downloaded);
    vi.mocked(commands.jimakuDownload).mockResolvedValue(downloaded);
    vi.mocked(commands.subdlTake).mockResolvedValue(
      ok({ path: null, fileName: "Film.en.forced.srt", language: "en", forced: true, hearingImpaired: false, byFileName: false }),
    );
  });

  it("fetches an OpenSubtitles result from OpenSubtitles and takes it like SubDL's", async () => {
    const onDownloaded = vi.fn();
    const { result } = renderHook(() => useSubdlDownloads("1", () => FILE, onDownloaded));
    let outcome = "";
    await act(async () => {
      outcome = await result.current.run(subtitle({}), "addToFile");
    });
    expect(outcome).toBe("done");
    expect(commands.opensubtitlesDownload).toHaveBeenCalledWith("opensubtitles:7", "/v/Film.mkv");
    expect(commands.subdlDownload).not.toHaveBeenCalled();
    expect(onDownloaded).toHaveBeenCalledTimes(1);
    expect(commands.subdlTake).toHaveBeenCalledWith(
      expect.objectContaining({ url: "opensubtitles:7", entry: "Film.en.srt", forced: true, mode: "addToFile" }),
    );
  });

  it("still fetches a SubDL result from SubDL", async () => {
    const { result } = renderHook(() => useSubdlDownloads("1", () => FILE, () => {}));
    await act(async () => {
      await result.current.run(subtitle({ source: "subdl", url: "/subtitle/1.zip", fileId: null }), "addToFile");
    });
    expect(commands.subdlDownload).toHaveBeenCalledWith("/subtitle/1.zip", "/v/Film.mkv");
    expect(commands.opensubtitlesDownload).not.toHaveBeenCalled();
  });

  it("fetches a SubSource result from SubSource (D194)", async () => {
    const { result } = renderHook(() => useSubdlDownloads("1", () => FILE, () => {}));
    await act(async () => {
      await result.current.run(subtitle({ source: "subSource", url: "subsource:12345", fileId: null }), "addToFile");
    });
    expect(commands.subsourceDownload).toHaveBeenCalledWith("subsource:12345", "/v/Film.mkv");
    expect(commands.subdlDownload).not.toHaveBeenCalled();
    expect(commands.opensubtitlesDownload).not.toHaveBeenCalled();
  });

  it("fetches a Jimaku file from Jimaku (D195)", async () => {
    const url = "https://jimaku.cc/entry/1/download/Frieren%20-%2003.srt";
    const { result } = renderHook(() => useSubdlDownloads("1", () => FILE, () => {}));
    await act(async () => {
      await result.current.run(subtitle({ source: "jimaku", url, fileId: null }), "addToFile");
    });
    expect(commands.jimakuDownload).toHaveBeenCalledWith(url, "/v/Film.mkv");
    expect(commands.subdlDownload).not.toHaveBeenCalled();
  });
});
