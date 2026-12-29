import { useId, useState, type ReactNode } from "react";
import { Check, ChevronRight, Info } from "lucide-react";
import type { Server } from "@/bindings";
import { ErrorLine } from "@/components/error-line";
import { Button } from "@/components/ui/button";
import { useHostKeyQuestion } from "@/hooks/use-host-key-question";
import type { SshReply, useServers } from "@/hooks/use-servers";
import { guideUser, removeKeyCommand, serverSteps } from "@/lib/ssh-guide";
import { cn } from "@/lib/utils";
import { HostKeyDialog } from "./host-key-dialog";
import { Command, ReplyLine } from "./server-ssh";

type Servers = ReturnType<typeof useServers>;

/**
 * Settings › Servers, below the list (D51): the setup guide for suspend by SSH, for the chosen
 * server. Its heading folds it in and out; the backend keeps that for the next start (open until
 * folded in). Three parts: in Muxo (user and password, done once the login works), on the
 * server once (the rule and a suspend by hand), then one suspend from Muxo (done once the
 * permission is checked). Without an SSH user the commands show `<user>`; they follow the
 * server's choice of polkit or sudo. The ways without a password login and back stay folded below.
 */
export function ServerGuide({
  server,
  servers,
  open,
  onOpenChange,
  error,
}: {
  server: Server | null;
  servers: Servers;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  /** Why the open or folded state could not be read or kept, else null. */
  error: string | null;
}) {
  const via = server?.suspendVia ?? "polkit";
  const user = guideUser(server?.sshUser ?? "");
  const hasUser = server !== null && server.sshUser !== "";
  const bodyId = useId();
  return (
    <section aria-labelledby="ssh-guide-title" className="flex flex-col gap-3 rounded-lg border bg-card px-4 py-4">
      <div className="flex flex-col gap-0.5">
        <h3 className="text-sm font-semibold">
          <button
            type="button"
            id="ssh-guide-title"
            aria-expanded={open}
            aria-controls={bodyId}
            title={open ? "Collapse" : "Expand"}
            onClick={() => onOpenChange(!open)}
            className="-mx-1 flex items-center gap-1.5 rounded-md px-1 text-left hover:text-foreground/80 focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring"
          >
            <ChevronRight
              className={cn("h-4 w-4 shrink-0 motion-safe:transition-transform", open && "rotate-90")}
              aria-hidden
            />
            Suspend by SSH – setup guide
          </button>
        </h3>
        {server && <span className="pl-5.5 text-xs text-muted-foreground">For {server.name}</span>}
        {error && <ErrorLine message={error} className="pl-5.5" />}
      </div>
      {open && (
        <div id={bodyId} className="flex flex-col gap-3">
          <p className="text-xs text-muted-foreground">
            Muxo needs the right to run <code className="font-mono">systemctl suspend</code> on the server without a
            password. <span className="font-medium text-foreground">polkit</span> (recommended) allows only suspend, only
            for this user, without sudo. <span className="font-medium text-foreground">sudo</span> allows only this one
            command without a password, for servers without polkit rules.{" "}
            {server ? (
              <>
                This server uses <span className="font-medium text-foreground">{via}</span>; change it with Edit.
              </>
            ) : (
              "The steps below are for polkit."
            )}
          </p>
          {!hasUser && (
            <p className="flex items-start gap-1.5 rounded-md bg-muted px-2.5 py-2 text-xs">
              <Info className="mt-px h-3.5 w-3.5 shrink-0 text-primary" aria-hidden />
              {server
                ? "Enter the SSH user of this server (Edit) to fill in the commands."
                : "Add a server first; the commands then use its SSH user."}
            </p>
          )}
          <Part n={1} title="In Muxo" done={server?.sshReady === true}>
            <span className="text-xs text-muted-foreground">
              Edit the server, enter the SSH user and the password of {user}, then Save. The first time, Muxo shows the
              server&apos;s fingerprint to compare before it sends the password. It adds its own key, which may only
              suspend, and does not keep the password.
            </span>
          </Part>
          <Part n={2} title="On the server, once">
            <ol className="flex flex-col gap-2.5">
              {serverSteps({ sshUser: server?.sshUser ?? "", suspendVia: via }).map((step) => (
                <li key={step.title} className="flex flex-col gap-1">
                  <span className="text-xs font-medium">{step.title}</span>
                  <span className="text-xs text-muted-foreground">{step.text}</span>
                  {step.command && <Command text={step.command} />}
                </li>
              ))}
            </ol>
          </Part>
          <Part n={3} title="Then" done={server?.suspendPermission === "ok"}>
            <span className="text-xs text-muted-foreground">
              Click Suspend in the header once – Muxo marks the permission as checked.
            </span>
          </Part>
          {server && (
            <div className="flex flex-col gap-1 border-t pt-2">
              {hasUser && (
                <Fold title="Server without password login">
                  <WithoutPassword key={server.id} server={server} servers={servers} />
                </Fold>
              )}
              <Fold title="Remove Muxo's key from the server">
                <span className="text-xs text-muted-foreground">
                  &quot;Reset&quot; only forgets the key in Muxo. On the server, this removes its line:
                </span>
                <Command text={removeKeyCommand(server.id)} />
              </Fold>
            </div>
          )}
        </div>
      )}
    </section>
  );
}

/** A numbered part of the guide; `done` puts a check mark beside its title. */
function Part({ n, title, done = false, children }: { n: number; title: string; done?: boolean; children: ReactNode }) {
  return (
    <div className="flex flex-col gap-1.5">
      <span className="flex items-center gap-1.5 text-xs font-semibold">
        {n}. {title}
        {done && (
          <span className="flex items-center gap-1 font-medium text-success">
            <Check className="h-3.5 w-3.5" aria-hidden />
            done
          </span>
        )}
      </span>
      {children}
    </div>
  );
}

/** A folded section at the end of the guide (native details: keyboard and screen readers work). */
function Fold({ title, children }: { title: string; children: ReactNode }) {
  return (
    <details className="group">
      <summary
        className={cn(
          "flex cursor-pointer list-none items-center gap-1 rounded-md py-1 text-xs font-medium",
          "focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring [&::-webkit-details-marker]:hidden",
        )}
      >
        <ChevronRight className="h-3.5 w-3.5 transition-transform group-open:rotate-90" aria-hidden />
        {title}
      </summary>
      <div className="flex flex-col gap-1 pt-1 pb-2 pl-5">{children}</div>
    </details>
  );
}

/** For a server that takes no passwords over SSH: the line to add by hand, then "Check". */
function WithoutPassword({ server, servers }: { server: Server; servers: Servers }) {
  const [line, setLine] = useState<string | null>(null);
  const [checking, setChecking] = useState(false);
  const [reply, setReply] = useState<SshReply | null>(null);
  const { question, askHostKey } = useHostKeyQuestion();
  return (
    <>
      <span className="text-xs text-muted-foreground">
        Add Muxo&apos;s key yourself: put this line into ~/.ssh/authorized_keys of {server.sshUser}, then click
        &quot;Check&quot;. It replaces part 1.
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
              const host = await askHostKey(server);
              setReply(host.ok ? await servers.confirm(server.id, host.confirmed) : host);
              setChecking(false);
            }}
          >
            {checking ? "Checking…" : server.sshReady ? "Checked" : "Check"}
          </Button>
        </>
      )}
      {reply && <ReplyLine reply={reply} />}
      {question && <HostKeyDialog {...question} />}
    </>
  );
}
