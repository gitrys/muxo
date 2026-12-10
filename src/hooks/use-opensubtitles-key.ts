import { commands } from "@/bindings";
import { useServiceKey, type KeyCommands } from "./use-service-key";

const OPENSUBTITLES: KeyCommands = {
  name: "OpenSubtitles",
  status: () => commands.opensubtitlesStatus(),
  set: (key) => commands.setOpensubtitlesKey(key),
  remove: () => commands.removeOpensubtitlesKey(),
};

/** The OpenSubtitles key from the window's side (D187); see `useServiceKey`. */
export function useOpenSubtitlesKey(active = true) {
  return useServiceKey(OPENSUBTITLES, active);
}
