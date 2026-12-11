import { commands } from "@/bindings";
import { useServiceKey, type KeyCommands } from "./use-service-key";

const SUBSOURCE: KeyCommands = {
  name: "SubSource",
  status: () => commands.subsourceStatus(),
  set: (key) => commands.setSubsourceKey(key),
  remove: () => commands.removeSubsourceKey(),
};

/** The SubSource key from the window's side (D194); see `useServiceKey`. */
export function useSubSourceKey(active = true) {
  return useServiceKey(SUBSOURCE, active);
}
