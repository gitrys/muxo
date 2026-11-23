import { useEffect, useState } from "react";
import { commands, events, type ServerInput, type ServerState } from "@/bindings";
import { messageOf, unwrap } from "@/lib/backend";
import { statusMap } from "@/lib/servers";
import { useBackendValue } from "./use-backend-value";

/**
 * The servers (D50): the list the backend keeps, whether each is online (first the snapshot,
 * then `ServerStatusChanged`), and the intents the window may send.
 */
export function useServers() {
  const list = useBackendValue(commands.servers, "The servers");
  const [states, setStates] = useState<Map<number, ServerState>>(new Map());
  const [statusError, setStatusError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    // The snapshot must not replace a newer change that arrived before it.
    let changed = false;
    let unlisten: (() => void) | undefined;
    events.serverStatusChanged
      .listen((event) => {
        if (!active) return;
        changed = true;
        setStates(statusMap(event.payload));
      })
      .then((stop) => {
        if (active) unlisten = stop;
        else stop();
      })
      .catch((e: unknown) => {
        if (active) setStatusError(`Server status updates are not received: ${String(e)}`);
      });
    unwrap(commands.serverStatuses, "The server status could not be read")
      .then((statuses) => {
        if (active && !changed) setStates(statusMap(statuses));
      })
      .catch((e: unknown) => {
        if (active) setStatusError(messageOf(e));
      });
    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

  return {
    servers: list.value,
    error: list.error,
    statusError,
    busy: list.busy,
    /** "checking" until the backend has checked the server. */
    stateOf: (id: number): ServerState => states.get(id) ?? "checking",
    add: (server: ServerInput) => list.save(() => commands.addServer(server)),
    update: (id: number, server: ServerInput) => list.save(() => commands.updateServer(id, server)),
    remove: (id: number) => list.save(() => commands.removeServer(id)),
    /** Resolves to the message when the packet could not be sent, else null. */
    wake: (id: number): Promise<string | null> =>
      unwrap(() => commands.wakeServer(id), "Wake on LAN could not be sent").then(
        () => null,
        (e: unknown) => messageOf(e),
      ),
  };
}
