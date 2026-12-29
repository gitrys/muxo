import { commands, type OnlineSource } from "@/bindings";
import { ONLINE_SOURCES, sourceName } from "@/lib/subdl";
import { useServiceKey, type KeyCommands } from "./use-service-key";

const commandsOf = (source: OnlineSource): KeyCommands => ({
  name: sourceName(source),
  status: () => commands.onlineKeyStatus(source),
  set: (key) => commands.setOnlineKey(source, key),
  remove: () => commands.removeOnlineKey(source),
});

/** Made once: `useServiceKey` needs commands that keep their identity. */
const KEYS = Object.fromEntries(ONLINE_SOURCES.map((source) => [source, commandsOf(source)])) as Record<
  OnlineSource,
  KeyCommands
>;

/** The key of a subtitle service from the window's side (D71, D249); see `useServiceKey`. */
export function useOnlineKey(source: OnlineSource, active = true) {
  return useServiceKey(KEYS[source], active);
}
