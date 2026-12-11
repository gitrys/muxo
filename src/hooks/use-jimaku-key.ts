import { commands } from "@/bindings";
import { useServiceKey, type KeyCommands } from "./use-service-key";

const JIMAKU: KeyCommands = {
  name: "Jimaku",
  status: () => commands.jimakuStatus(),
  set: (key) => commands.setJimakuKey(key),
  remove: () => commands.removeJimakuKey(),
};

/** The Jimaku key from the window's side (D195); see `useServiceKey`. */
export function useJimakuKey(active = true) {
  return useServiceKey(JIMAKU, active);
}
