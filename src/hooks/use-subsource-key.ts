import { commands } from "@/bindings";
import { useServiceKey, type KeyCommands } from "./use-service-key";

const SUBSOURCE: KeyCommands = {
  name: "SubSource",
  status: () => commands.onlineKeyStatus("subSource"),
  set: (key) => commands.setOnlineKey("subSource", key),
  remove: () => commands.removeOnlineKey("subSource"),
};

/** The SubSource key from the window's side (D194); see `useServiceKey`. */
export function useSubSourceKey(active = true) {
  return useServiceKey(SUBSOURCE, active);
}
