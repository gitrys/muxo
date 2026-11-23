import type { LibraryFile_Serialize } from "@/bindings";

/** What the chips of the details heading tell about the tracks that are kept (D49). */
export type KeptTracks = {
  /** The codec label of the first kept video track, e.g. "HEVC"; null without one. */
  videoFormat: string | null;
  audio: number;
  subtitles: number;
};

/** The kept tracks of an analysed file, as the proposal decides them; null before the analysis. */
export function keptTracks(file: LibraryFile_Serialize): KeptTracks | null {
  if (file.status.status !== "ready") return null;
  const kinds = new Map(file.status.tracks.map((t) => [t.id, t.kind]));
  const kept = file.status.proposal.tracks.filter((t) => t.keep);
  const ofKind = (kind: string) => kept.filter((t) => kinds.get(t.id) === kind);
  return {
    videoFormat: ofKind("video")[0]?.codec || null,
    audio: ofKind("audio").length,
    subtitles: ofKind("subtitles").length,
  };
}

/** "1 audio · 2 subtitles", as in the old app. */
export function countsLabel({ audio, subtitles }: KeptTracks): string {
  return `${audio} audio · ${subtitles} ${subtitles === 1 ? "subtitle" : "subtitles"}`;
}
