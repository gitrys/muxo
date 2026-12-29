import { commands } from "@/bindings";
import { useServiceKey, type KeyCommands } from "./use-service-key";

const JIMAKU: KeyCommands = {
  name: "Jimaku",
  status: () => commands.onlineKeyStatus("jimaku"),
  set: (key) => commands.setOnlineKey("jimaku", key),
  remove: () => commands.removeOnlineKey("jimaku"),
};

/** The Jimaku key from the window's side (D195); see `useServiceKey`. */
export function useJimakuKey(active = true) {
  return useServiceKey(JIMAKU, active);
}
