/**
 * Which parts of a cue the HI removal takes out, for the "Before" column of its preview (D75).
 * Taken over from the old app (`utils/removed-text-segments.ts`): compares word by word
 * (whitespace kept as its own tokens) with a longest common subsequence; cues are a few lines
 * long, so the quadratic table is small.
 */

export type TextSegment = { text: string; removed: boolean };

function tokenize(text: string): string[] {
  return text.match(/\s+|[^\s]+/g) ?? [];
}

export function removedSegments(before: string, after: string): TextSegment[] {
  const a = tokenize(before);
  const b = tokenize(after);
  // lcs[i][j] = length of the common subsequence of a[i..] and b[j..]
  const lcs: number[][] = Array.from({ length: a.length + 1 }, () => new Array<number>(b.length + 1).fill(0));
  for (let i = a.length - 1; i >= 0; i--) {
    for (let j = b.length - 1; j >= 0; j--) {
      lcs[i]![j] = a[i] === b[j] ? lcs[i + 1]![j + 1]! + 1 : Math.max(lcs[i + 1]![j]!, lcs[i]![j + 1]!);
    }
  }

  const segments: TextSegment[] = [];
  const push = (text: string, removed: boolean) => {
    const last = segments[segments.length - 1];
    if (last && last.removed === removed) last.text += text;
    else segments.push({ text, removed });
  };
  let i = 0;
  let j = 0;
  while (i < a.length) {
    if (j < b.length && a[i] === b[j]) {
      push(a[i]!, false);
      i++;
      j++;
    } else if (j < b.length && lcs[i]![j + 1]! > lcs[i + 1]![j]!) {
      j++;
    } else {
      // Whitespace next to a removed word belongs to the removal, otherwise gaps look odd.
      push(a[i]!, true);
      i++;
    }
  }
  // Pure whitespace marked as removed would show an empty highlight; keep it plain.
  return segments.map((s) => (s.removed && s.text.trim() === "" ? { ...s, removed: false } : s));
}

/** The cues of a cue list that match a filter: in the text, the start time or the number. */
export function filterCues<T extends { index: number; start: string; text: string }>(cues: T[], filter: string): T[] {
  const q = filter.trim().toLowerCase();
  if (q === "") return cues;
  return cues.filter((cue) => cue.text.toLowerCase().includes(q) || cue.start.includes(q) || String(cue.index) === q);
}
