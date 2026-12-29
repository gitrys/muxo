import { commands } from "@/bindings";
import { useServiceKey, type KeyCommands } from "./use-service-key";

const SUBDL: KeyCommands = {
  name: "SubDL",
  status: () => commands.onlineKeyStatus("subdl"),
  set: (key) => commands.setOnlineKey("subdl", key),
  remove: () => commands.removeOnlineKey("subdl"),
};

/** The SubDL key from the window's side (D71); see `useServiceKey`. */
export function useSubdlKey(active = true) {
  return useServiceKey(SUBDL, active);
}
