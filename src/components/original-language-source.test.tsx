import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { LibraryFile_Serialize } from "@/bindings";
import { OriginalLanguageSource } from "./original-language-dialog";

/** A file whose original language comes from TMDB, its match uncertain or not. */
function file(uncertain: boolean): LibraryFile_Serialize {
  return {
    path: "/a.mkv",
    name: "a.mkv",
    facts: {
      needsReview: uncertain,
      tmdbUncertain: uncertain,
      original: {
        code: "fr",
        reason: uncertain
          ? "TMDB, uncertain match: Inception (2010)"
          : "TMDB: Inception (2010)",
        uncertain,
      },
      subtitles: [],
    },
  } as unknown as LibraryFile_Serialize;
}

describe("OriginalLanguageSource (D185)", () => {
  it("offers to confirm an uncertain TMDB match", async () => {
    const onConfirm = vi.fn();
    render(<OriginalLanguageSource file={file(true)} onConfirm={onConfirm} />);
    await userEvent.click(screen.getByRole("button", { name: "Confirm" }));
    expect(onConfirm).toHaveBeenCalledOnce();
  });

  it("offers nothing for a sure match", () => {
    render(<OriginalLanguageSource file={file(false)} onConfirm={vi.fn()} />);
    expect(screen.queryByRole("button", { name: "Confirm" })).toBeNull();
  });
});
