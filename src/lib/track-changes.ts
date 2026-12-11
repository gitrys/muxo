import type { ReasonSource, SubtitleKind, TrackProposal_Serialize } from "@/bindings";
import { FLAG_KEYS, FLAGS } from "@/lib/track-flags";

/**
 * The lines of an open row of the track table, as text. What the remux changes, where a track
 * stands and which flags it carries the backend says (`TrackProposal.changes`, `.flags`, D89);
 * these only word it.
 */

/** A language as the table shows it: upper case, "UND" for none. */
function languageText(value: string | null): string {
  return (value ?? "und").toUpperCase();
}

function nameText(value: string | null): string {
  return value ? `“${value}”` : "no title";
}

/** The kinds of subtitles as the table names them. */
export const SUBTITLE_KIND: Record<SubtitleKind, string> = {
  forced: "Forced",
  full: "Full",
  sdh: "SDH",
  commentary: "Commentary",
};

/** The words in a title that already say a subtitle's kind (W4, D206). */
const KIND_WORDS: Record<SubtitleKind, RegExp> = {
  forced: /\b(?:forced|foreign)\b/i,
  full: /\b(?:full|complete)\b/i,
  sdh: /\b(?:sdh|hi|cc|hearing impaired)\b/i,
  commentary: /\bcomment(?:ary|s)?\b/i,
};

/**
 * Whether the kind pill beside a subtitle's title adds anything (W4, D206): not when the title
 * says the kind already ("Forced English" with Forced). Without a title it does.
 */
export function kindPillShown(kind: SubtitleKind, title: string | null): boolean {
  return title === null || !KIND_WORDS[kind].test(title);
}

/** Why a track is where the rules put it: they give no reason of their own for the order. */
const ORDER_REASON = "Order of the rules: kind, slot, channels, format";

/**
 * One line of an open row: a value of the track (`label`, e.g. "Name “a” → “b”" or "Default on")
 * and why it is so (`reason`). `changed` is true when the remux writes it differently from the
 * file; the other lines name a value that stays, so each reason has its value beside it. `source`
 * is the setting behind the reason (D54), `null` when none decides it.
 */
export type ChangeRow = { label: string; changed: boolean; reason: string | null; source: ReasonSource | null };

/** "Kept: slot 1 of …" → "Slot 1 of …": the line's label says "Kept" already. */
function keepReasonText(reason: string): string {
  const rest = reason.replace(/^(Kept|Removed):\s*/, "");
  return rest.charAt(0).toUpperCase() + rest.slice(1);
}

/**
 * Every line of an open row, in this order: kept or removed, moved, kind, language, name, flags.
 * A line is there when its value changes or has a reason. A removed track changes nothing but
 * being removed; its other lines say what the rules would write. `profileIndex` is the profile
 * that applies (`Proposal.profileIndex`): the order of the rules comes from it.
 */
export function changeRows(proposal: TrackProposal_Serialize, profileIndex: number | null = null): ChangeRow[] {
  const { changes } = proposal;
  const rows: ChangeRow[] = [
    {
      label: changes.removed ? "Removed" : "Kept",
      changed: changes.removed,
      reason: keepReasonText(proposal.keepReason),
      source: proposal.keepSource,
    },
  ];
  if (changes.moved && changes.position) {
    rows.push({
      label: `Moved ${changes.position.inFile} → ${changes.position.proposed}`,
      changed: true,
      reason: proposal.positionManual ? "Set by you" : ORDER_REASON,
      source: proposal.positionManual || profileIndex === null ? null : { kind: "profile", index: profileIndex },
    });
  }
  if (proposal.subtitleKind && proposal.subtitleKindReason) {
    rows.push({
      label: `Kind ${SUBTITLE_KIND[proposal.subtitleKind]}`,
      changed: false,
      reason: proposal.subtitleKindReason,
      source: proposal.subtitleKindSource,
    });
  }
  const { language, name } = proposal;
  if (changes.language || language.reason) {
    rows.push({
      label: changes.language
        ? `Lang ${languageText(language.inFile)} → ${languageText(language.value)}`
        : `Lang ${languageText(language.value)}`,
      changed: changes.language,
      reason: language.reason,
      source: language.source,
    });
  }
  if (changes.name || name.reason) {
    rows.push({
      label: changes.name ? `Name ${nameText(name.inFile)} → ${nameText(name.value)}` : `Name ${nameText(name.value)}`,
      changed: changes.name,
      reason: name.reason,
      source: name.source,
    });
  }
  for (const key of FLAG_KEYS) {
    const decision = proposal[key];
    const flagChanged = changes.flags.includes(key);
    if (flagChanged || decision.reason) {
      rows.push({
        label: `${FLAGS[key].label} ${decision.value ? "on" : "off"}`,
        changed: flagChanged,
        reason: decision.reason,
        source: decision.source,
      });
    }
  }
  return rows;
}

/**
 * What the remux writes differently from the file for one track, in short, for the tooltip of
 * "Why": "Removed", or e.g. "Moved 2 → 1", "Lang EN → DE", "Name “a” → “b”", "Default on".
 * Empty when the track stays as it is. The changed lines of `changeRows`, so both say the same.
 */
export function changesOf(proposal: TrackProposal_Serialize): string[] {
  return changeRows(proposal)
    .filter((row) => row.changed)
    .map((row) => row.label);
}
