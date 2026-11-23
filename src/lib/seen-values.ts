/**
 * Channel counts and codecs seen in analysed files that the draft rules have no name for (D46):
 * what the boxes "Seen without a name" next to the name tables list, and what the notice after an
 * analysis says. The backend notes the values; the draft decides what counts as named, so a row
 * added in the editor takes its value off the list at once.
 */
import type { SeenValue, TrackKind } from "@/bindings";

/** One entry of a box: the value to put into a new row, how it reads, in how many files. */
export type Unnamed = { value: string; label: string; files: number };

function plural(n: number, one: string, many: string): string {
  return `${n} ${n === 1 ? one : many}`;
}

/** Channel counts without a row in the channel names. */
export function unnamedChannels(seen: readonly SeenValue[], rows: readonly [number, string][]): Unnamed[] {
  const named = new Set(rows.map(([count]) => count));
  return seen
    .filter((v) => v.kind === "channels" && !named.has(Number(v.value)))
    .map((v) => ({ value: v.value, label: plural(Number(v.value), "channel", "channels"), files: v.files }));
}

const KIND_LABEL: Record<TrackKind, string> = { video: "video", audio: "audio", subtitles: "subtitles", other: "other" };

/** Codecs of the given track kinds without a row (codec names, or subtitle formats). */
export function unnamedCodecs(
  seen: readonly SeenValue[],
  rows: readonly [string, string][],
  kinds: readonly TrackKind[],
): Unnamed[] {
  const named = new Set(rows.map(([codec]) => codec.trim().toLowerCase()));
  const byCodec = new Map<string, Unnamed>();
  for (const v of seen) {
    if (v.kind !== "codec" || !kinds.includes(v.trackKind) || named.has(v.value.toLowerCase())) continue;
    // One entry per codec; the kinds it was seen with go into its label.
    const known = byCodec.get(v.value.toLowerCase());
    if (known) {
      known.files += v.files;
      known.label = `${known.label}, ${KIND_LABEL[v.trackKind]}`;
    } else {
      byCodec.set(v.value.toLowerCase(), { value: v.value, label: `${v.value} · ${KIND_LABEL[v.trackKind]}`, files: v.files });
    }
  }
  return [...byCodec.values()];
}

/** The text of the notice after an analysis found channel counts or subtitle codecs without a name. */
export function newUnnamedText(values: readonly SeenValue[]): string | null {
  const channels = values.filter((v) => v.kind === "channels").map((v) => v.value);
  const formats = values.filter((v) => v.kind === "codec").map((v) => v.value);
  const parts = [
    channels.length > 0 && `channel ${channels.length === 1 ? "count" : "counts"} ${channels.join(", ")} without a channel name`,
    formats.length > 0 && `subtitle ${formats.length === 1 ? "codec" : "codecs"} ${formats.join(", ")} without a format`,
  ].filter((part): part is string => typeof part === "string");
  if (parts.length === 0) return null;
  return `New in the analysed files: ${parts.join("; ")}.`;
}
