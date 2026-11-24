import type { Proposal_Serialize, TrackProposal_Serialize, Track_Serialize } from "@/bindings";
import { FLAGS, flagsFor, type FlagKey } from "@/lib/track-flags";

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

/**
 * What the remux writes differently from the file for one track, in short, for the part
 * "Changes" of an open row and the tooltip of its "Why": "Removed", or e.g. "Moved 2 → 1", "Lang EN → DE", "Name “a” → “b”", "Default on".
 * Empty when the track stays as it is.
 */
export function changesOf(track: Track_Serialize, proposal: TrackProposal_Serialize, position: Position): string[] {
  if (!proposal.keep) return ["Removed"];
  const diff = diffOf(track, proposal, position);
  const changes: string[] = [];
  if (diff.moved && position) changes.push(`Moved ${position.inFile} → ${position.proposed}`);
  const { language, name } = proposal;
  if (diff.language) changes.push(`Lang ${languageText(language.inFile)} → ${languageText(language.value)}`);
  if (diff.name) changes.push(`Name ${nameText(name.inFile)} → ${nameText(name.value)}`);
  for (const key of diff.flags) changes.push(`${FLAGS[key].label} ${proposal[key].value ? "on" : "off"}`);
  return changes;
}
