import type { TrackKind } from "@/bindings";

export type FlagKey = "default" | "forced" | "hearingImpaired" | "commentary" | "original" | "enabled";

/**
 * Every flag: `short` heads its column (D39, explained in the legend), `word` is its button with
 * the setting "Words" (D42, as in the old app), `label` names it in change lists and reasons,
 * `title` is the full name.
 */
export const FLAGS: Record<FlagKey, { short: string; word: string; label: string; title: string }> = {
  default: { short: "D", word: "Default", label: "Default", title: "Default track" },
  forced: { short: "F", word: "Forced", label: "Forced", title: "Forced display" },
  hearingImpaired: { short: "HI", word: "SDH", label: "HI", title: "Hearing impaired" },
  commentary: { short: "C", word: "Comm.", label: "Comm.", title: "Commentary" },
  original: { short: "O", word: "Original", label: "Orig.", title: "Original language" },
  enabled: { short: "E", word: "Enabled", label: "Enabled", title: "Track is enabled" },
};

/** Every flag, in the order the table shows them. */
export const FLAG_KEYS = Object.keys(FLAGS) as FlagKey[];

/** The flags a track of this kind can carry. */
export function flagsFor(kind: TrackKind): FlagKey[] {
  switch (kind) {
    case "video":
      return ["default", "original", "enabled"];
    case "audio":
      return ["default", "hearingImpaired", "commentary", "original", "enabled"];
    case "subtitles":
      return ["default", "forced", "hearingImpaired", "commentary", "original", "enabled"];
    case "other":
      return [];
  }
}
