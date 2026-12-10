import { commands } from "@/bindings";
import { useServiceKey, type KeyCommands } from "./use-service-key";

const SUBDL: KeyCommands = {
  name: "SubDL",
  status: () => commands.subdlStatus(),
  set: (key) => commands.setSubdlKey(key),
  remove: () => commands.removeSubdlKey(),
};

/** The SubDL key from the window's side (D71); see `useServiceKey`. */
export function useSubdlKey(active = true) {
  return useServiceKey(SUBDL, active);
}
