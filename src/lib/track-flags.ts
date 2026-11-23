import type { TrackKind } from "@/bindings";

export type FlagKey = "default" | "forced" | "hearingImpaired" | "commentary" | "original" | "enabled";

/**
 * Every flag: `short` heads its column (D39, explained in the legend), `label` names it in change
 * lists and reasons, `title` is the full name.
 */
export const FLAGS: Record<FlagKey, { short: string; label: string; title: string }> = {
  default: { short: "D", label: "Default", title: "Default track" },
  forced: { short: "F", label: "Forced", title: "Forced display" },
  hearingImpaired: { short: "HI", label: "HI", title: "Hearing impaired" },
  commentary: { short: "C", label: "Comm.", title: "Commentary" },
  original: { short: "O", label: "Orig.", title: "Original language" },
  enabled: { short: "E", label: "Enabled", title: "Track is enabled" },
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
