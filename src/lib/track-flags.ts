import { TRACK_FLAGS, type TrackFlag, type TrackKind } from "@/bindings";

/** Whether a track of `kind` carries `flag`, by the backend's list per kind (`TRACK_FLAGS`, D89). */
export function carries(kind: TrackKind, flag: TrackFlag): boolean {
  return (TRACK_FLAGS[kind] as readonly TrackFlag[]).includes(flag);
}

/**
 * How the window names every flag: `short` heads its column (D39, explained in the legend), `word`
 * is its button with the setting "Words" (D42, as in the old app), `label` names it in change
 * lists and reasons, `title` is the full name. Which flags a track carries says the backend
 * ([`carries`], D89).
 */
export const FLAGS: Record<TrackFlag, { short: string; word: string; label: string; title: string }> = {
  default: { short: "D", word: "Default", label: "Default", title: "Default track" },
  forced: { short: "F", word: "Forced", label: "Forced", title: "Forced display" },
  hearingImpaired: { short: "HI", word: "SDH", label: "HI", title: "Hearing impaired" },
  commentary: { short: "C", word: "Comm.", label: "Comm.", title: "Commentary" },
  original: { short: "O", word: "Original", label: "Orig.", title: "Original language" },
  enabled: { short: "E", word: "Enabled", label: "Enabled", title: "Track is enabled" },
};

/** Every flag, in the order the table shows them (the same as `TrackFlag::ALL` in the backend). */
export const FLAG_KEYS = Object.keys(FLAGS) as TrackFlag[];
