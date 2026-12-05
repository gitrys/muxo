import type { CueRow } from "@/bindings";

/**
 * Comparing the cues of two subtitle tracks (D159). The timing of B against A is found first: a
 * constant offset, or one that grows over the file (another speed). Then the cues are lined up
 * like a text diff, in order: a cue of A and one of B share a row when they fall at the same time
 * once the timing is taken out; a cue only one track has gets a row of its own with a gap on the
 * other side, so the two columns never drift apart.
 */

export type CueStatus = "same" | "text" | "time" | "onlyA" | "onlyB";

export type ComparedRow = {
  a: CueRow | null;
  b: CueRow | null;
  status: CueStatus;
  /** For a pair: how much later B starts than A, once the timing of the whole track is out. */
  shiftMs: number | null;
};

export type CueTiming = {
  /** How much later B is than A at A's first and last cue (negative: earlier). */
  startMs: number;
  endMs: number;
};

export type CueComparison = {
  rows: ComparedRow[];
  counts: Record<CueStatus, number>;
  timing: CueTiming;
};

/** A pair counts as at another time when B starts this much off, once the timing is out. */
export const TIME_TOLERANCE_MS = 200;
/** Two cues may pair when they overlap or start at most this far apart, once the timing is out. */
const PAIR_WINDOW_MS = 1_500;
/** How far B may be off A when looking for the timing. */
const SEARCH_MS = 10 * 60_000;
const BUCKET_MS = 100;
/** Cues of A per stretch whose offset is found on its own. */
const STRETCH = 40;
/** Below this over the whole file, a changing offset counts as constant. */
const DRIFT_MIN_MS = 300;

/** Text as compared: without formatting tags, in lower case, with single spaces. */
export function normalCueText(text: string): string {
  return text
    .replace(/<[^>]*>/g, "")
    .replace(/\{[^}]*\}/g, "")
    .toLowerCase()
    .replace(/\s+/g, " ")
    .trim();
}

function bigrams(text: string): Map<string, number> {
  const grams = new Map<string, number>();
  for (let i = 0; i + 1 < text.length; i++) {
    const gram = text.slice(i, i + 2);
    grams.set(gram, (grams.get(gram) ?? 0) + 1);
  }
  return grams;
}

/** How alike two normalized texts are, 0 to 1 (Dice coefficient of letter pairs). */
export function textSimilarity(a: string, b: string): number {
  if (a === b) return 1;
  if (a.length < 2 || b.length < 2) return 0;
  const ga = bigrams(a);
  const gb = bigrams(b);
  let shared = 0;
  for (const [gram, n] of ga) shared += Math.min(n, gb.get(gram) ?? 0);
  return (2 * shared) / (a.length - 1 + (b.length - 1));
}

function median(values: number[]): number {
  const sorted = [...values].sort((x, y) => x - y);
  const mid = Math.floor(sorted.length / 2);
  return sorted.length % 2 === 1 ? sorted[mid] : (sorted[mid - 1] + sorted[mid]) / 2;
}

/** Index of the first of `starts` (sorted) at or after `ms`. */
function firstFrom(starts: readonly number[], ms: number): number {
  let lo = 0;
  let hi = starts.length;
  while (lo < hi) {
    const mid = (lo + hi) >> 1;
    if (starts[mid] < ms) lo = mid + 1;
    else hi = mid;
  }
  return lo;
}

/**
 * The offset most cues of `stretch` share with a cue of B, or null when none stands out: every
 * distance to a B cue within the search window votes for its 100 ms bucket and its neighbours;
 * the winner is refined to the median of the distances near it.
 */
function stretchOffset(stretch: readonly CueRow[], bStarts: readonly number[]): number | null {
  const votes = new Map<number, number>();
  const distances: number[] = [];
  for (const cue of stretch) {
    const from = firstFrom(bStarts, cue.startMs - SEARCH_MS);
    for (let j = from; j < bStarts.length && bStarts[j] <= cue.startMs + SEARCH_MS; j++) {
      const d = bStarts[j] - cue.startMs;
      distances.push(d);
      const bucket = Math.round(d / BUCKET_MS);
      for (const k of [bucket - 1, bucket, bucket + 1]) votes.set(k, (votes.get(k) ?? 0) + 1);
    }
  }
  let best: number | null = null;
  let bestVotes = 0;
  for (const [bucket, n] of votes) {
    if (n > bestVotes || (n === bestVotes && best !== null && Math.abs(bucket) < Math.abs(best))) {
      best = bucket;
      bestVotes = n;
    }
  }
  // At least a third of the stretch must agree (a cue votes once for each bucket next to its own).
  if (best === null || bestVotes < Math.max(2, Math.ceil(stretch.length / 3))) return null;
  const centre = best * BUCKET_MS;
  const near = distances.filter((d) => Math.abs(d - centre) <= 1.5 * BUCKET_MS);
  return near.length > 0 ? median(near) : centre;
}

/**
 * How much later B is than A at A's time `t`: offset + rate × t, found per stretch of A and
 * joined by a line robust to stretches that went wrong (Theil–Sen). Constant when the change
 * over the file is under 300 ms; 0 when no stretch agrees.
 */
export function cueTimingModel(a: readonly CueRow[], b: readonly CueRow[]): (t: number) => number {
  const bStarts = b.map((cue) => cue.startMs);
  const points: { t: number; d: number }[] = [];
  for (let i = 0; i < a.length; i += STRETCH) {
    const stretch = a.slice(i, i + STRETCH);
    const d = stretchOffset(stretch, bStarts);
    if (d !== null) points.push({ t: median(stretch.map((cue) => cue.startMs)), d });
  }
  if (points.length === 0) return () => 0;
  const constant = median(points.map((p) => p.d));
  if (points.length === 1) return () => constant;
  const slopes: number[] = [];
  for (let i = 0; i < points.length; i++)
    for (let j = i + 1; j < points.length; j++)
      if (points[j].t !== points[i].t) slopes.push((points[j].d - points[i].d) / (points[j].t - points[i].t));
  const rate = slopes.length > 0 ? median(slopes) : 0;
  const span = (a[a.length - 1]?.startMs ?? 0) - (a[0]?.startMs ?? 0);
  if (Math.abs(rate * span) < DRIFT_MIN_MS) return () => constant;
  const offset = median(points.map((p) => p.d - rate * p.t));
  return (t) => offset + rate * t;
}

const GAP_A = 1;
const GAP_B = 2;
const PAIR = 3;

/** Lines up the cues of A and B (see the module comment). */
export function compareCues(a: readonly CueRow[], b: readonly CueRow[]): CueComparison {
  const model = cueTimingModel(a, b);
  const shiftOf = (x: CueRow, y: CueRow) => y.startMs - (x.startMs + model(x.startMs));
  const textA = a.map((cue) => normalCueText(cue.text));
  const textB = b.map((cue) => normalCueText(cue.text));
  // The B cues that can pair with A cue i: [from[i], to[i]).
  const bStarts = b.map((cue) => cue.startMs);
  const longestB = b.reduce((most, cue) => Math.max(most, cue.endMs - cue.startMs), 0);
  const from = a.map((x) => firstFrom(bStarts, x.startMs + model(x.startMs) - Math.max(longestB, PAIR_WINDOW_MS)));
  const to = a.map((x) => firstFrom(bStarts, x.endMs + model(x.startMs) + PAIR_WINDOW_MS + 1));
  const pairScore = (i: number, j: number): number | null => {
    if (j < from[i] || j >= to[i]) return null;
    const x = a[i];
    const y = b[j];
    const lag = model(x.startMs);
    const overlap = y.startMs < x.endMs + lag && x.startMs + lag < y.endMs;
    const shift = Math.abs(shiftOf(x, y));
    if (!overlap && shift > PAIR_WINDOW_MS) return null;
    return 2 + 2 * textSimilarity(textA[i], textB[j]) - Math.min(1, shift / PAIR_WINDOW_MS);
  };

  // Best total score of pairs for the first i cues of A and j of B; gaps score nothing.
  const n = a.length;
  const m = b.length;
  const width = m + 1;
  const score = new Float64Array((n + 1) * width);
  const step = new Uint8Array((n + 1) * width);
  for (let i = 1; i <= n; i++) step[i * width] = GAP_A;
  for (let j = 1; j <= m; j++) step[j] = GAP_B;
  for (let i = 1; i <= n; i++) {
    for (let j = 1; j <= m; j++) {
      const here = i * width + j;
      let best = score[here - width];
      let how = GAP_A;
      if (score[here - 1] > best) {
        best = score[here - 1];
        how = GAP_B;
      }
      const pair = pairScore(i - 1, j - 1);
      if (pair !== null && score[here - width - 1] + pair > best) {
        best = score[here - width - 1] + pair;
        how = PAIR;
      }
      score[here] = best;
      step[here] = how;
    }
  }

  const rows: ComparedRow[] = [];
  let i = n;
  let j = m;
  while (i > 0 || j > 0) {
    const how = step[i * width + j];
    if (how === PAIR) {
      const x = a[i - 1];
      const y = b[j - 1];
      const shift = Math.round(shiftOf(x, y));
      const status: CueStatus =
        textA[i - 1] !== textB[j - 1] ? "text" : Math.abs(shift) > TIME_TOLERANCE_MS ? "time" : "same";
      rows.push({ a: x, b: y, status, shiftMs: shift });
      i--;
      j--;
    } else if (how === GAP_A) {
      rows.push({ a: a[i - 1], b: null, status: "onlyA", shiftMs: null });
      i--;
    } else {
      rows.push({ a: null, b: b[j - 1], status: "onlyB", shiftMs: null });
      j--;
    }
  }
  rows.reverse();
  // Cues without a partner next to each other stand in the order of their time.
  const at = (row: ComparedRow) => (row.a !== null ? row.a.startMs + model(row.a.startMs) : (row.b?.startMs ?? 0));
  for (let start = 0; start < rows.length; ) {
    let end = start;
    while (end < rows.length && rows[end].shiftMs === null) end++;
    if (end - start > 1) rows.splice(start, end - start, ...rows.slice(start, end).sort((x, y) => at(x) - at(y)));
    start = end + 1;
  }

  const counts: Record<CueStatus, number> = { same: 0, text: 0, time: 0, onlyA: 0, onlyB: 0 };
  for (const row of rows) counts[row.status]++;
  const first = a[0]?.startMs ?? 0;
  const last = a[a.length - 1]?.startMs ?? 0;
  return { rows, counts, timing: { startMs: Math.round(model(first)), endMs: Math.round(model(last)) } };
}

function seconds(ms: number): string {
  return `${(Math.abs(ms) / 1000).toFixed(1)} s`;
}

function minutes(ms: number): string {
  return `${Math.max(1, Math.round(ms / 60_000))} min`;
}

/** "B is 0.5 s later", "B drifts from 0.2 s earlier to 2.1 s later over 48 min", "Same timing". */
export function timingText(timing: CueTiming, spanMs: number): string {
  const side = (ms: number) => `${seconds(ms)} ${ms < 0 ? "earlier" : "later"}`;
  if (Math.abs(timing.endMs - timing.startMs) >= DRIFT_MIN_MS)
    return `B drifts from ${side(timing.startMs)} to ${side(timing.endMs)} over ${minutes(spanMs)}`;
  if (Math.abs(timing.startMs) < BUCKET_MS) return "Same timing";
  return `B is ${side(timing.startMs)}`;
}

/** "380 same · 12 different text · 4 other time · 162 only in A · 14 only in B": what is not 0. */
export function countsText(counts: Record<CueStatus, number>): string {
  const parts: [CueStatus, string][] = [
    ["same", "same"],
    ["text", "different text"],
    ["time", "other time"],
    ["onlyA", "only in A"],
    ["onlyB", "only in B"],
  ];
  const shown = parts.filter(([status]) => counts[status] > 0).map(([status, label]) => `${counts[status]} ${label}`);
  return shown.length > 0 ? shown.join(" · ") : "No cues";
}

/** The rows shown: only differences when asked, then those whose text, time or number holds `filter`. */
export function shownRows(rows: readonly ComparedRow[], onlyDifferences: boolean, filter: string): ComparedRow[] {
  const q = filter.trim().toLowerCase();
  const holds = (cue: CueRow | null) =>
    cue !== null && (cue.text.toLowerCase().includes(q) || cue.start.includes(q) || String(cue.index) === q);
  return rows.filter(
    (row) => (!onlyDifferences || row.status !== "same") && (q === "" || holds(row.a) || holds(row.b)),
  );
}

/** A subtitle track to compare with: its id, language and kind (Full, SDH, Forced). */
export type CompareCandidate = { id: number; language: string | null; kind: string | null };

/**
 * The track B starts as for A: another of the same language and kind (the likely duplicate),
 * else of the same language, else the first other; null when there is none.
 */
export function defaultPartner(a: CompareCandidate, candidates: readonly CompareCandidate[]): number | null {
  const others = candidates.filter((c) => c.id !== a.id);
  const same = others.find((c) => c.language === a.language && c.kind === a.kind);
  return (same ?? others.find((c) => c.language === a.language) ?? others[0])?.id ?? null;
}

/** A subtitle track the dialog can offer: what `defaultPartner` needs and how to name it. */
export type CompareTrack = CompareCandidate & { label: string };

/**
 * The subtitle tracks of a file whose cues can be read (`cuesBlocked` is null), with the language
 * and kind the proposal gives them, named like "View cues…" names a track.
 */
export function compareTracks(
  tracks: readonly { id: number; kind: string; language: string | null; name: string | null }[],
  proposals: readonly { id: number; language: { value: string | null }; subtitleKind: string | null }[],
  checks: readonly { track: number; cuesBlocked: string | null }[],
  label: (track: { id: number; language: string | null; name: string | null }) => string,
): CompareTrack[] {
  return tracks
    .filter((t) => t.kind === "subtitles" && (checks.find((c) => c.track === t.id)?.cuesBlocked ?? null) === null)
    .map((t) => {
      const proposal = proposals.find((p) => p.id === t.id);
      return {
        id: t.id,
        label: label(t),
        language: proposal?.language.value ?? t.language,
        kind: proposal?.subtitleKind ?? null,
      };
    });
}

/** Why "Compare cues…" cannot start from track `id`: its cues cannot be read, or no other track's can. */
export function compareBlocked(id: number, cuesBlocked: string | null, tracks: readonly CompareTrack[]): string | null {
  if (cuesBlocked !== null) return cuesBlocked;
  return tracks.some((t) => t.id !== id) ? null : "No other subtitle track of this file can be read to compare with.";
}
