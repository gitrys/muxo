import { useState } from "react";
import { Info } from "lucide-react";
import type { Server } from "@/bindings";
import { Button } from "@/components/ui/button";
import type { SshReply, useServers } from "@/hooks/use-servers";
import { guideSteps, removeKeyCommand } from "@/lib/ssh-guide";
import { Command, ReplyLine } from "./server-ssh";

type Servers = ReturnType<typeof useServers>;

/**
 * Settings › Servers, right column (D51): the setup guide for suspend by SSH, always shown, for the
 * chosen server. Without an SSH user the commands show `<user>`; they follow the server's choice
 * of polkit or sudo.
 */
export function ServerGuide({ server, servers }: { server: Server | null; servers: Servers }) {
  const via = server?.suspendVia ?? "polkit";
  const hasUser = server !== null && server.sshUser !== "";
  return (
    <section aria-labelledby="ssh-guide-title" className="flex flex-col gap-3 rounded-lg border bg-card px-4 py-4">
      <div className="flex flex-col gap-0.5">
        <h3 id="ssh-guide-title" className="text-sm font-semibold">
          Suspend by SSH – setup guide
        </h3>
        {server && <span className="text-xs text-muted-foreground">For {server.name}</span>}
      </div>
      <div className="flex flex-col gap-1.5 text-xs text-muted-foreground">
        <p>
          Muxo needs the right to run <code className="font-mono">systemctl suspend</code> on the server without a
          password. <span className="font-medium text-foreground">polkit</span> (recommended) allows only suspend, only
          for this user, without sudo. <span className="font-medium text-foreground">sudo</span> allows only this one
          command without a password, for servers without polkit rules.
        </p>
        <p>
          {server ? (
            <>
              This server uses <span className="font-medium text-foreground">{via}</span>; change it with Edit.
            </>
          ) : (
            "The steps below are for polkit."
          )}
        </p>
      </div>
      {!hasUser && (
        <p className="flex items-start gap-1.5 rounded-md bg-muted px-2.5 py-2 text-xs">
          <Info className="mt-px h-3.5 w-3.5 shrink-0 text-primary" aria-hidden />
          {server
            ? "Enter the SSH user of this server (Edit) to fill in the commands."
            : "Add a server first; the commands then use its SSH user."}
        </p>
      )}
      <ol className="flex flex-col gap-3">
        {guideSteps({ sshUser: server?.sshUser ?? "", suspendVia: via }).map((step, i) => (
          <li key={step.title} className="flex flex-col gap-1">
            <span className="text-xs font-medium">
              {i + 1}. {step.title}
            </span>
            <span className="text-xs text-muted-foreground">{step.text}</span>
            {step.command && <Command text={step.command} />}
          </li>
        ))}
      </ol>
      {server && hasUser && <WithoutPassword key={server.id} server={server} servers={servers} />}
      {server && (
        <div className="flex flex-col gap-1 border-t pt-3">
          <span className="text-xs font-medium">Remove Muxo&apos;s key from the server</span>
          <span className="text-xs text-muted-foreground">
            &quot;Reset&quot; only forgets the key in Muxo. On the server, this removes its line:
          </span>
          <Command text={removeKeyCommand(server.id)} />
        </div>
      )}
    </section>
  );
}

/** For a server that takes no passwords over SSH: the line to add by hand, then "Check". */
function WithoutPassword({ server, servers }: { server: Server; servers: Servers }) {
  const [line, setLine] = useState<string | null>(null);
  const [checking, setChecking] = useState(false);
  const [reply, setReply] = useState<SshReply | null>(null);
  return (
    <div className="flex flex-col gap-1 border-t pt-3">
      <span className="text-xs font-medium">Server without password login</span>
      <span className="text-xs text-muted-foreground">
        Add Muxo&apos;s key yourself: put this line into ~/.ssh/authorized_keys of {server.sshUser}, then click
        &quot;Check&quot;. It replaces steps 4 and 5.
      </span>
      {line === null ? (
        <Button
          size="sm"
          variant="outline"
          className="self-start"
          onClick={async () => {
            const result = await servers.keyLine(server.id);
            if (result.ok) setLine(result.text);
            else setReply(result);
          }}
        >
          Show the line
        </Button>
      ) : (
        <>
          <Command text={line} />
          <Button
            size="sm"
            variant="outline"
            className="self-start"
            disabled={checking || server.sshReady}
            onClick={async () => {
              setChecking(true);
              setReply(null);
              setReply(await servers.confirm(server.id));
              setChecking(false);
            }}
          >
            {checking ? "Checking…" : server.sshReady ? "Checked" : "Check"}
          </Button>
        </>
      )}
      {reply && <ReplyLine reply={reply} />}
    </div>
  );
}
