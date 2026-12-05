import type { ReasonSource } from "@/bindings";
import { RULE_PAGES, type RulePage } from "@/lib/rule-draft";

/**
 * Where the setting behind a reason is (D54): a settings page and the section to open it at
 * (`SettingsSection` `id`), or the file's original language, which its own dialog sets.
 */
export type SourceTarget =
  | { kind: "settings"; page: RulePage; anchor: string; label: string }
  | { kind: "originalLanguage"; label: string };

/** The section of each source on its page; a profile's is its place in the list. */
const SECTIONS: Record<Exclude<ReasonSource["kind"], "profile" | "originalLanguage">, [RulePage, string, string]> = {
  profiles: ["profiles", "all-profiles", "All profiles"],
  subtitleKeywords: ["subtitle-kinds", "subtitle-keywords", "Keywords in the title"],
  forcedByCues: ["subtitle-kinds", "forced-by-cues", "Forced by cue count"],
  languageCorrection: ["language-correction", "language-corrections", "Rules, first match wins"],
  languageMapping: ["language-correction", "language-mappings", "Same language"],
  dubSubtitles: ["duplicates", "dub-subtitles", "Remove by title"],
  subtitleFormats: ["duplicates", "subtitle-formats", "Subtitle formats"],
  videoName: ["track-names", "video-name", "Video track"],
  audioNames: ["track-names", "audio-names", "Audio tracks"],
  subtitleNames: ["track-names", "subtitle-names", "Subtitles"],
};

/** The anchor of a profile's section in the profile editor. */
export function profileAnchor(index: number): string {
  return `profile-${index}`;
}

function pageTitle(page: RulePage): string {
  return RULE_PAGES.find((p) => p.id === page)?.title ?? page;
}

/**
 * Where a source leads, named as the link's tooltip says it ("Subtitle kinds › Keywords in the
 * title"). `profileName` names a profile source; the proposal carries the one that applies.
 */
export function sourceTarget(source: ReasonSource, profileName: string | null): SourceTarget {
  switch (source.kind) {
    case "originalLanguage":
      return { kind: "originalLanguage", label: "Original language of this file" };
    case "profile":
      return {
        kind: "settings",
        page: "profiles",
        anchor: profileAnchor(source.index),
        label: `${pageTitle("profiles")} › ${profileName ?? `Profile ${source.index + 1}`}`,
      };
    default: {
      const [page, anchor, section] = SECTIONS[source.kind];
      return { kind: "settings", page, anchor, label: `${pageTitle(page)} › ${section}` };
    }
  }
}
