/**
 * A rough strength of a password in bits (D214): its length times log2 of the character pool its
 * kinds of characters span (lower case, upper case, digits, other ASCII, anything else). It cannot
 * see words or patterns, so it says too much for "Password123!"; a rough guide, never a check.
 */
export function passwordBits(password: string): number {
  const chars = [...password];
  if (chars.length === 0) return 0;
  // Repeats of one character add nothing: "aaaaaaaaaaaa" is as weak as "a".
  if (new Set(chars).size === 1) return Math.log2(26);
  let pool = 0;
  if (chars.some((c) => /[a-z]/.test(c))) pool += 26;
  if (chars.some((c) => /[A-Z]/.test(c))) pool += 26;
  if (chars.some((c) => /[0-9]/.test(c))) pool += 10;
  if (chars.some((c) => /[ -/:-@[-`{-~]/.test(c))) pool += 33;
  if (chars.some((c) => c.codePointAt(0)! > 126)) pool += 100;
  return Math.round(chars.length * Math.log2(pool));
}

export type Strength = "weak" | "fair" | "strong";

/** Below 50 bits weak, below 75 fair, else strong (a guide for an offline guess at the file). */
export function strengthOf(bits: number): Strength {
  return bits < 50 ? "weak" : bits < 75 ? "fair" : "strong";
}
