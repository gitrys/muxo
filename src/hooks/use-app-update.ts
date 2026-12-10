import { useEffect, useState } from "react";
import { commands, type AppUpdate_Serialize as AppUpdate } from "@/bindings";
import { messageOf, refusalOf, unwrap } from "@/lib/backend";
import { showToast } from "@/lib/toasts";

/** Opens the page of the newer Muxo in the browser; a refusal shows as a warning. */
export async function openReleasePage() {
  const refusal = await refusalOf(() => commands.openReleasePage(), "Opening the release page failed");
  if (refusal !== null) showToast(refusal, "warning");
}

/**
 * Looks once at start for a newer Muxo (D177) and returns what is known, for the activity center
 * (D193), which shows a newer version until it is installed or dismissed; no toast. The backend
 * asks GitHub only when the search is switched on and a day has passed, else it answers with the
 * version found before. A failed search stays quiet here: the backend logs it and Settings › About
 * shows it.
 */
export function useAppUpdateAtStart(): AppUpdate | null {
  const [update, setUpdate] = useState<AppUpdate | null>(null);
  useEffect(() => {
    let gone = false;
    void (async () => {
      try {
        const found = await unwrap(() => commands.checkAppUpdate(false), "Looking for a newer Muxo failed");
        if (!gone) setUpdate(found);
      } catch (e: unknown) {
        console.warn(messageOf(e));
      }
    })();
    return () => {
      gone = true;
    };
  }, []);
  return update;
}

/** The state of the search in one line, for Settings › About. */
export function updateLine(update: AppUpdate): string {
  const { state } = update;
  // A version found before stays true when a later search fails.
  if (update.newer) {
    const failed = state.error === null ? "" : ` The last check failed: ${state.error}`;
    return `Muxo ${state.latest} is available.${failed}`;
  }
  if (state.error !== null) return `Could not check: ${state.error}`;
  if (state.checkedAt === null) return "Not checked yet.";
  return `Up to date · checked ${new Date(state.checkedAt * 1000).toLocaleString()}`;
}
