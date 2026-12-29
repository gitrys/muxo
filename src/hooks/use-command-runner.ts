import { useCallback, useState } from "react";
import { outcomeOf, type Outcome } from "@/lib/backend";

/**
 * Runs the commands behind buttons with one error line for all of them: a new action clears the
 * message of the last one, and a refusal, or a call that did not reach the backend, sets it. The
 * answer comes back for what the action does with it.
 */
export function useCommandRunner() {
  const [error, setError] = useState<string | null>(null);

  const run = useCallback(async <T>(call: () => Promise<Outcome<T>>, failed: string): Promise<Outcome<T>> => {
    setError(null);
    const result = await outcomeOf(call, failed);
    if (result.status === "error") setError(result.error.message);
    return result;
  }, []);

  return { error, setError, run };
}
