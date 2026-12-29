import { useState } from "react";
import { commands, type HostKey, type Server } from "@/bindings";
import { messageOf, unwrap } from "@/lib/backend";

type Asked = Pick<Server, "id" | "name" | "sshUser" | "address" | "sshPort">;

/** What `HostKeyDialog` shows and answers. */
export type HostKeyQuestion = { server: Asked; hostKey: HostKey; onAnswer: (matches: boolean) => void };

/** Go on with the fingerprint the user confirmed (null: Muxo remembers the host key), or why not. */
export type HostKeyAnswer = { ok: true; confirmed: string | null } | { ok: false; text: string };

/**
 * Asks at the first contact with a server whether its host key is the right one, before Muxo
 * sends anything (D250). The caller shows `question` with `HostKeyDialog`.
 */
export function useHostKeyQuestion() {
  const [question, setQuestion] = useState<HostKeyQuestion | null>(null);

  const askHostKey = async (server: Asked): Promise<HostKeyAnswer> => {
    let hostKey: HostKey | null;
    try {
      hostKey = await unwrap(() => commands.serverSshHostKey(server.id), "The host key could not be read");
    } catch (e) {
      return { ok: false, text: messageOf(e) };
    }
    if (hostKey === null) return { ok: true, confirmed: null };
    const shown = hostKey;
    const matches = await new Promise<boolean>((resolve) =>
      setQuestion({ server, hostKey: shown, onAnswer: resolve }),
    );
    setQuestion(null);
    return matches
      ? { ok: true, confirmed: shown.fingerprint }
      : { ok: false, text: "The fingerprint was not confirmed, so Muxo did not log in." };
  };

  return { question, askHostKey };
}
