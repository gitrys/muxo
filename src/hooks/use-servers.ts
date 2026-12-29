import { useEffect, useState } from "react";
import { commands, events, type ServerInput, type ServerState, type SuspendOutcome } from "@/bindings";
import { messageOf, unwrap } from "@/lib/backend";
import { statusMap } from "@/lib/servers";
import { useBackendValue } from "./use-backend-value";

/** What an SSH action ended with, for a line under the server. */
export type SshReply = { ok: boolean; text: string };

const failed = (e: unknown): SshReply => ({ ok: false, text: messageOf(e) });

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
    /** Adds a server; resolves to its id, or null when the backend refused it (see `error`). */
    add: async (server: ServerInput): Promise<number | null> => {
      const before = new Set((list.value ?? []).map((s) => s.id));
      const added: { id: number | null } = { id: null };
      const ok = await list.update(
        () => commands.addServer(server),
        (servers) => {
          added.id = servers.find((s) => !before.has(s.id))?.id ?? null;
          return servers;
        },
      );
      return ok ? added.id : null;
    },
    update: (id: number, server: ServerInput) => list.save(() => commands.updateServer(id, server)),
    remove: (id: number) => list.save(() => commands.removeServer(id)),
    /**
     * Sets up suspend by SSH with the password, used once and never kept (D51). `confirmed` is the
     * fingerprint from `useHostKeyQuestion`.
     */
    setUp: (id: number, password: string, confirmed: string | null): Promise<SshReply> =>
      unwrap(() => commands.setUpServerSsh(id, password, confirmed), "SSH could not be set up").then((done) => {
        list.replace(done.servers);
        return { ok: true, text: `Ready: Muxo's key is on the server (host key ${done.fingerprint}).` };
      }, failed),
    /** The authorized_keys line, for a server that takes no passwords. */
    keyLine: (id: number): Promise<SshReply> =>
      unwrap(() => commands.serverSshKeyLine(id), "The key could not be made").then(
        (line) => ({ ok: true, text: line }),
        failed,
      ),
    /** Checks the line added by hand and finishes the setup. */
    confirm: (id: number, confirmed: string | null): Promise<SshReply> =>
      unwrap(() => commands.confirmServerSsh(id, confirmed), "The key could not be checked").then((done) => {
        list.replace(done.servers);
        return { ok: true, text: `Ready: Muxo's key works (host key ${done.fingerprint}).` };
      }, failed),
    test: (id: number): Promise<SshReply> =>
      unwrap(() => commands.testServerSsh(id), "The SSH test failed").then(
        (fingerprint) => ({
          ok: true,
          text: `Login works (host key ${fingerprint}). Whether the server lets it suspend shows the first suspend.`,
        }),
        failed,
      ),
    reset: (id: number) => list.save(() => commands.resetServerSsh(id)),
    /**
     * Resolves to the outcome, or to the message why the server did not suspend. Reads the list
     * again afterwards: the attempt tells whether the server lets the user suspend (D51).
     */
    suspend: async (id: number): Promise<SuspendOutcome | string> => {
      const result = await unwrap(() => commands.suspendServer(id), "Suspend failed").then(
        (outcome) => outcome,
        (e: unknown) => messageOf(e),
      );
      await unwrap(commands.servers, "The servers could not be read").then(list.replace, () => undefined);
      return result;
    },
    /** Resolves to the message when the packet could not be sent, else null. */
    wake: (id: number): Promise<string | null> =>
      unwrap(() => commands.wakeServer(id), "Wake on LAN could not be sent").then(
        () => null,
        (e: unknown) => messageOf(e),
      ),
  };
}
