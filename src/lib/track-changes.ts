import type { LibraryFile_Serialize, Proposal_Serialize, TrackProposal_Serialize, Track_Serialize } from "@/bindings";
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
 * How one kept track differs from the file (D53): the one place these rules live, for the
 * "Changes" column and the summary in the file list.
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
 * What the remux writes differently from the file for one track, in short, for the "Changes"
 * column: "Removed", or e.g. "Moved 2 → 1", "Lang EN → DE", "Name “a” → “b”", "Default on".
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

/** How many tracks of a file the remux changes, by kind of change (D53, as the old app counted). */
export type ChangeSummary = {
  /** Tracks of the file itself that are left out. */
  removed: number;
  /** Added subtitle files that are kept. */
  added: number;
  renamed: number;
  moved: number;
  /** Kept tracks with at least one flag that differs from the file. */
  flags: number;
  /** Kept tracks whose language differs from the file. */
  language: number;
};

/**
 * The changes of an analysed file against the file on disk, counted per track; `null` before
 * the analysis. Added subtitle files count as "added" only, since the file has nothing to compare
 * them with.
 */
export function changeSummary(file: LibraryFile_Serialize): ChangeSummary | null {
  if (file.status.status !== "ready") return null;
  const { tracks, proposal } = file.status;
  const byId = new Map(tracks.map((t) => [t.id, t]));
  const positions = keptPositions(proposal);
  const summary: ChangeSummary = { removed: 0, added: 0, renamed: 0, moved: 0, flags: 0, language: 0 };
  for (const p of proposal.tracks) {
    const track = byId.get(p.id);
    if (track === undefined) continue;
    if (track.external !== null) {
      if (p.keep) summary.added += 1;
      continue;
    }
    if (!p.keep) {
      summary.removed += 1;
      continue;
    }
    const diff = diffOf(track, p, positions.get(p.id));
    if (diff.moved) summary.moved += 1;
    if (diff.name) summary.renamed += 1;
    if (diff.language) summary.language += 1;
    if (diff.flags.length > 0) summary.flags += 1;
  }
  return summary;
}

/** The summary as short parts, most important first: "−2 tracks", "+1 added", "3 renamed", … */
export function summaryParts(summary: ChangeSummary): string[] {
  const parts: string[] = [];
  if (summary.removed > 0) parts.push(`−${summary.removed} ${summary.removed === 1 ? "track" : "tracks"}`);
  if (summary.added > 0) parts.push(`+${summary.added} added`);
  if (summary.renamed > 0) parts.push(`${summary.renamed} renamed`);
  if (summary.moved > 0) parts.push(`${summary.moved} moved`);
  if (summary.flags > 0) parts.push(`${summary.flags} ${summary.flags === 1 ? "flag" : "flags"}`);
  if (summary.language > 0) parts.push(`${summary.language} language`);
  return parts;
}
