import type { Proposal_Serialize, TrackProposal_Serialize, Track_Serialize } from "@/bindings";
import { FLAGS, flagsFor } from "@/lib/track-flags";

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

/**
 * What the remux writes differently from the file for one track, in short, for the "Changes"
 * column: "Removed", or e.g. "Moved 2 → 1", "Lang EN → DE", "Name “a” → “b”", "Default on".
 * Empty when the track stays as it is.
 */
export function changesOf(
  track: Track_Serialize,
  proposal: TrackProposal_Serialize,
  position: { inFile: number; proposed: number } | undefined,
): string[] {
  if (!proposal.keep) return ["Removed"];
  const changes: string[] = [];
  if (position && position.inFile !== position.proposed) {
    changes.push(`Moved ${position.inFile} → ${position.proposed}`);
  }
  const { language, name } = proposal;
  if (language.value !== language.inFile) {
    changes.push(`Lang ${languageText(language.inFile)} → ${languageText(language.value)}`);
  }
  if ((name.value ?? "") !== (name.inFile ?? "")) {
    changes.push(`Name ${nameText(name.inFile)} → ${nameText(name.value)}`);
  }
  for (const key of flagsFor(track.kind)) {
    const after = proposal[key].value;
    if (track.flags[key] !== after) changes.push(`${FLAGS[key].label} ${after ? "on" : "off"}`);
  }
  return changes;
}
