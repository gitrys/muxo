/**
 * Calling the backend from the window (ta_06 B3). Every command answers `{ status: "ok", data }`
 * or `{ status: "error", error }` (AppError); a call that cannot reach the backend rejects.
 */

/** What a command answers. */
export type Outcome<T> = { status: "ok"; data: T } | { status: "error"; error: { message: string } };

/**
 * What a command answers, also when the call did not reach the backend: then an error like the
 * backend's own, "<failed>: <reason>".
 */
export function outcomeOf<T>(call: () => Promise<Outcome<T>>, failed: string): Promise<Outcome<T>> {
  return call().catch((e: unknown): Outcome<T> => ({ status: "error", error: { message: `${failed}: ${String(e)}` } }));
}

/**
 * The data of a command, or an `Error` with the message to show: the backend's own, or
 * "<failed>: <reason>" when the call did not reach it.
 */
export async function unwrap<T>(call: () => Promise<Outcome<T>>, failed: string): Promise<T> {
  const result = await outcomeOf(call, failed);
  if (result.status === "error") throw new Error(result.error.message);
  return result.data;
}

/**
 * The refusal of a command as the message to show, or `null` when it went through; like `unwrap`
 * for a call whose answer carries nothing to use.
 */
export async function refusalOf(call: () => Promise<Outcome<unknown>>, failed: string): Promise<string | null> {
  try {
    await unwrap(call, failed);
    return null;
  } catch (e: unknown) {
    return messageOf(e);
  }
}

/** The message of something thrown, for showing it. */
export function messageOf(e: unknown): string {
  return e instanceof Error ? e.message : String(e);
}

/**
 * Runs `call` for each item, one after the other (D117), so one failure does not hide another:
 * the items that went through and those that did not, each with the message `unwrap` gives.
 */
export async function inTurn<I, T>(
  items: readonly I[],
  call: (item: I) => Promise<Outcome<T>>,
  failed: string,
): Promise<{ done: I[]; failed: { item: I; message: string }[] }> {
  const done: I[] = [];
  const failures: { item: I; message: string }[] = [];
  for (const item of items) {
    try {
      await unwrap(() => call(item), failed);
      done.push(item);
    } catch (e: unknown) {
      failures.push({ item, message: messageOf(e) });
    }
  }
  return { done, failed: failures };
}
