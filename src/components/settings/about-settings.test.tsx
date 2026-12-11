import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { APP_VERSION, commands, type AppUpdate_Serialize } from "@/bindings";
import tmdbLogo from "@/assets/tmdb-logo.svg";
import { AboutSettings } from "./about-settings";
import { TmdbSettings } from "./tmdb-settings";

// The TMDB page reads its limits on its own; they play no part here. The update search answers
// only where a test says so (D177).
vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  const never = () => new Promise<never>(() => {});
  return {
    ...actual,
    commands: {
      ...actual.commands,
      tmdbLimits: vi.fn(never),
      defaultTmdbLimits: vi.fn(never),
      appUpdate: vi.fn(never),
      checkAppUpdate: vi.fn(never),
      setAppUpdateCheck: vi.fn(never),
      openReleasePage: vi.fn(never),
    },
  };
});

const ok = <T,>(data: T) => ({ status: "ok" as const, data });

/** The search as the backend answers it: last asked at `checkedAt` (seconds), found `latest`. */
function answer(change: Partial<AppUpdate_Serialize["state"]> = {}, newer = false): AppUpdate_Serialize {
  return {
    state: { checkAtStart: true, checkedAt: null, latest: null, error: null, ...change },
    current: APP_VERSION,
    newer,
    checkedNow: false,
  };
}

/** The sentence TMDB's API terms ask for (D110). */
const NOTICE =
  "This application uses TMDB and the TMDB APIs but is not endorsed, certified, or otherwise approved by TMDB.";

/** The section with this title. */
const section = (title: string) => {
  const heading = screen.getByRole("heading", { name: title });
  const found = heading.closest("section");
  if (found === null) throw new Error(`no section around ${title}`);
  return found;
};

describe("AboutSettings (D110)", () => {
  it("names Muxo with its version, license and the address of the repository", () => {
    render(<AboutSettings />);
    const muxo = section("Muxo");

    expect(APP_VERSION).toMatch(/^\d+\.\d+\.\d+$/);
    expect(within(muxo).getByText(APP_VERSION).closest("p")?.textContent).toBe(`Muxo ${APP_VERSION}`);
    expect(within(muxo).getByText("GPL-3.0-or-later")).toBeTruthy();
    expect(within(muxo).getByText("https://github.com/gitrys/muxo")).toBeTruthy();
    expect(within(muxo).getByRole("button", { name: "Copy the address of Source code" })).toBeTruthy();
  });

  it("credits TMDB with its logo and the required sentence under Data sources", () => {
    render(<AboutSettings />);
    const sources = section("Data sources");

    const logo = within(sources).getByRole("img", { name: "TMDB" });
    // TMDB's approved logo, the file as it came (D110).
    expect(logo.getAttribute("src")).toBe(tmdbLogo);
    const notice = within(sources).getByText((_, element) => element?.tagName === "P" && (element.textContent ?? "").includes(NOTICE));
    expect(notice.compareDocumentPosition(logo) & Node.DOCUMENT_POSITION_PRECEDING).toBeTruthy();
    expect(within(sources).getByText("https://www.themoviedb.org/")).toBeTruthy();
    expect(within(sources).getByText("https://subdl.com/")).toBeTruthy();
    expect(within(sources).getByText("https://www.opensubtitles.com/")).toBeTruthy();
  });

  it("copies the address of each row and says Copied", async () => {
    const user = userEvent.setup();
    render(<AboutSettings />);

    const buttons = screen.getAllByRole("button", { name: /^Copy the address of / });
    // Source code, TMDB, SubDL, OpenSubtitles and the eight tools.
    expect(buttons).toHaveLength(13);
    for (const button of buttons) {
      const row = button.closest<HTMLElement>("[data-setting]");
      if (row === null) throw new Error("copy button outside a row");
      const address = within(row).getByText(/^https:\/\//).textContent;
      await user.click(button);
      await expect(navigator.clipboard.readText()).resolves.toBe(address);
      expect(button.textContent).toBe("Copied");
    }
  });
});

describe("AboutSettings, Updates (D177)", () => {
  it("says it has not looked yet, switches the search at start off and saves it", async () => {
    vi.mocked(commands.appUpdate).mockResolvedValue(ok(answer()));
    vi.mocked(commands.setAppUpdateCheck).mockResolvedValue(ok(answer({ checkAtStart: false })));
    render(<AboutSettings />);
    const updates = section("Updates");

    expect(await within(updates).findByText("Not checked yet.")).toBeTruthy();
    const toggle = within(updates).getByRole("switch", { name: "Check for a new version at start" });
    expect(toggle.getAttribute("aria-checked")).toBe("true");
    await userEvent.click(toggle);
    expect(commands.setAppUpdateCheck).toHaveBeenCalledWith(false);
    expect(toggle.getAttribute("aria-checked")).toBe("false");
    expect(within(updates).queryByRole("button", { name: "Release page" })).toBeNull();
  });

  it("“Check now” finds a newer Muxo and “Release page” opens it", async () => {
    vi.mocked(commands.appUpdate).mockResolvedValue(ok(answer({ checkedAt: 1_000, latest: APP_VERSION })));
    vi.mocked(commands.checkAppUpdate).mockResolvedValue(ok(answer({ checkedAt: 2_000, latest: "99.0.0" }, true)));
    vi.mocked(commands.openReleasePage).mockResolvedValue(ok(null));
    render(<AboutSettings />);
    const updates = section("Updates");

    expect(await within(updates).findByText(/^Up to date · checked /)).toBeTruthy();
    await userEvent.click(within(updates).getByRole("button", { name: "Check now" }));
    expect(commands.checkAppUpdate).toHaveBeenCalledWith(true);
    expect(await within(updates).findByText("Muxo 99.0.0 is available.")).toBeTruthy();
    await userEvent.click(within(updates).getByRole("button", { name: "Release page" }));
    expect(commands.openReleasePage).toHaveBeenCalledTimes(1);
  });

  it("shows why the last search failed", async () => {
    vi.mocked(commands.appUpdate).mockResolvedValue(
      ok(answer({ checkedAt: 1_000, error: "api.github.com does not answer." })),
    );
    render(<AboutSettings />);
    expect(await within(section("Updates")).findByText("Could not check: api.github.com does not answer.")).toBeTruthy();
  });
});

describe("TmdbSettings, Data source (D110)", () => {
  it("keeps the sentence and points to the credits under About", () => {
    const tmdb = {
      status: null,
      error: null,
      busy: false,
      saveKey: vi.fn(),
      removeKey: vi.fn(),
    } as unknown as Parameters<typeof TmdbSettings>[0]["tmdb"];
    render(<TmdbSettings tmdb={tmdb} />);

    const text = section("Data source").textContent;
    expect(text).toContain(NOTICE);
    expect(text).toContain("The credits are under Settings › About.");
  });
});
