import type { Proposal_Serialize, ReasonSource, SubtitleKind, TrackProposal_Serialize, Track_Serialize } from "@/bindings";
import { FLAG_KEYS, FLAGS, flagsFor, type FlagKey } from "@/lib/track-flags";

/**
 * Where each kept track stands among the kept tracks: in the file's order and in the proposed
 * order (both 1-based). Removed tracks do not count, so removing a track alone moves nothing.
 */
export function keptPositions(proposal: Proposal_Serialize): Map<number, { inFile: number; proposed: number }> {
  const kept = proposal.tracks.filter((t) => t.keep).map((t) => t.id);
  const inFileOrder = [...kept].sort((a, b) => a - b);
  return new Map(
    kept.map((id, index) => [id, { inFile: inFileOrder.indexOf(id) + 1, proposed: index + 1 }]),
  );
}

/** A language as the table shows it: upper case, "UND" for none. */
function languageText(value: string | null): string {
  return (value ?? "und").toUpperCase();
}

function nameText(value: string | null): string {
  return value ? `“${value}”` : "no title";
}

type Position = { inFile: number; proposed: number } | undefined;

/**
 * How one kept track differs from the file: the one place these rules live (D53).
 */
type TrackDiff = { moved: boolean; language: boolean; name: boolean; flags: FlagKey[] };

function diffOf(track: Track_Serialize, proposal: TrackProposal_Serialize, position: Position): TrackDiff {
  return {
    moved: position !== undefined && position.inFile !== position.proposed,
    language: proposal.language.value !== proposal.language.inFile,
    name: (proposal.name.value ?? "") !== (proposal.name.inFile ?? ""),
    flags: flagsFor(track.kind).filter((key) => track.flags[key] !== proposal[key].value),
  };
}

/** The kinds of subtitles as the table names them. */
export const SUBTITLE_KIND: Record<SubtitleKind, string> = {
  forced: "Forced",
  full: "Full",
  sdh: "SDH",
  commentary: "Commentary",
};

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
export function changeRows(
  track: Track_Serialize,
  proposal: TrackProposal_Serialize,
  position: Position,
  profileIndex: number | null = null,
): ChangeRow[] {
  const diff = diffOf(track, proposal, position);
  const kept = proposal.keep;
  const rows: ChangeRow[] = [
    {
      label: kept ? "Kept" : "Removed",
      changed: !kept,
      reason: keepReasonText(proposal.keepReason),
      source: proposal.keepSource,
    },
  ];
  if (kept && diff.moved && position) {
    rows.push({
      label: `Moved ${position.inFile} → ${position.proposed}`,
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
  const languageChanged = kept && diff.language;
  if (languageChanged || language.reason) {
    rows.push({
      label: languageChanged
        ? `Lang ${languageText(language.inFile)} → ${languageText(language.value)}`
        : `Lang ${languageText(language.value)}`,
      changed: languageChanged,
      reason: language.reason,
      source: language.source,
    });
  }
  const nameChanged = kept && diff.name;
  if (nameChanged || name.reason) {
    rows.push({
      label: nameChanged ? `Name ${nameText(name.inFile)} → ${nameText(name.value)}` : `Name ${nameText(name.value)}`,
      changed: nameChanged,
      reason: name.reason,
      source: name.source,
    });
  }
  for (const key of FLAG_KEYS) {
    const decision = proposal[key];
    const flagChanged = kept && diff.flags.includes(key);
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
export function changesOf(track: Track_Serialize, proposal: TrackProposal_Serialize, position: Position): string[] {
  return changeRows(track, proposal, position)
    .filter((row) => row.changed)
    .map((row) => row.label);
}
