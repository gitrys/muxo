/**
 * Calling the backend from the window (ta_06 B3). Every command answers `{ status: "ok", data }`
 * or `{ status: "error", error }` (AppError); a call that cannot reach the backend rejects.
 */

/** What a command answers. */
export type Outcome<T> = { status: "ok"; data: T } | { status: "error"; error: { message: string } };

/**
 * The data of a command, or an `Error` with the message to show: the backend's own, or
 * "<failed>: <reason>" when the call did not reach it.
 */
export async function unwrap<T>(call: () => Promise<Outcome<T>>, failed: string): Promise<T> {
  // A call that could not reach the backend at all becomes an error like the backend's own.
  const result = await call().catch(
    (e: unknown): Outcome<T> => ({ status: "error", error: { message: `${failed}: ${String(e)}` } }),
  );
  if (result.status === "error") throw new Error(result.error.message);
  return result.data;
}

/** The message of something thrown, for showing it. */
export function messageOf(e: unknown): string {
  return e instanceof Error ? e.message : String(e);
}
