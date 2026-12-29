/**
 * Whether two values differ at most in spaces at the ends of their texts. The backend trims what it
 * keeps; a field the user is still typing in ("Web ", before the next word) must not lose the
 * space when its page saves by itself (D207).
 */
export function sameButSpaces(a: unknown, b: unknown): boolean {
  const trimmed = (value: unknown) => JSON.stringify(value, (_, v: unknown) => (typeof v === "string" ? v.trim() : v));
  return trimmed(a) === trimmed(b);
}
