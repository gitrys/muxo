import type { TrackKind } from "@/bindings";

export type FlagKey = "default" | "forced" | "hearingImpaired" | "commentary" | "original" | "enabled";

/** Short label (column heads, change lists) and full name of every flag. */
export const FLAGS: Record<FlagKey, { label: string; title: string }> = {
  default: { label: "Default", title: "Default track" },
  forced: { label: "Forced", title: "Forced display" },
  hearingImpaired: { label: "HI", title: "Hearing impaired" },
  commentary: { label: "Comm.", title: "Commentary" },
  original: { label: "Orig.", title: "Original language" },
  enabled: { label: "Enabled", title: "Track is enabled" },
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
