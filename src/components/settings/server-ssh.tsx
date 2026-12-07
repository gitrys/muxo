import { useState } from "react";
import { Check, CircleAlert, CircleCheck, CircleDashed, KeyRound, LoaderCircle, X } from "lucide-react";
import type { Server, SuspendPermission } from "@/bindings";
import { CopyButton } from "@/components/copy-button";
import { Button } from "@/components/ui/button";
import type { SshReply, useServers } from "@/hooks/use-servers";
import { cn } from "@/lib/utils";

type Servers = ReturnType<typeof useServers>;

const VIA_LABEL = { polkit: "polkit", sudo: "sudo" } as const;

/**
 * Suspend by SSH for one server in Settings › Servers (D51): two states, the login (Muxo's key on
 * the server) and the suspend permission on the server (known only after a suspend from Muxo),
 * with "Test" and "Reset". The password goes into the server form; the guide stands below the
 * list (`server-guide.tsx`).
 */
export function ServerSsh({ server, servers, locked }: { server: Server; servers: Servers; locked: boolean }) {
  const [asking, setAsking] = useState(false);
  const [busy, setBusy] = useState<string | null>(null);
  const [reply, setReply] = useState<SshReply | null>(null);

  if (server.sshUser === "") {
    return (
      <p className="pl-5 text-xs text-muted-foreground">
        Suspend: enter an SSH user (edit the server) to suspend it from the header; the setup guide shows how to
        prepare the server.
      </p>
    );
  }

  const act = async (label: string, action: () => Promise<SshReply>) => {
    setBusy(label);
    setReply(null);
    const result = await action();
    setBusy(null);
    setReply(result);
    return result;
  };
  const off = locked || busy !== null;

  return (
    <div className="flex flex-col gap-2 pl-5">
      <div className="flex flex-wrap items-center gap-x-2 gap-y-1 text-xs">
        <KeyRound className="h-3.5 w-3.5 text-muted-foreground" aria-hidden />
        <span className="font-medium">Suspend</span>
        <span className="min-w-0 truncate text-muted-foreground select-text">
          {server.sshUser}@{server.address}:{server.sshPort} · via {VIA_LABEL[server.suspendVia]}
        </span>
        <span className="ml-auto flex shrink-0 items-center gap-1">
          {asking ? (
            <span role="group" aria-label={`Forget Muxo's key for ${server.name}?`} className="flex items-center gap-2">
              <span className="text-muted-foreground">Forget Muxo&apos;s key for {server.name}?</span>
              <Button
                size="sm"
                variant="destructive"
                autoFocus
                onClick={() => {
                  setAsking(false);
                  setReply(null);
                  void servers.reset(server.id);
                }}
              >
                Reset
              </Button>
              <Button size="sm" variant="ghost" onClick={() => setAsking(false)}>
                Cancel
              </Button>
            </span>
          ) : server.sshReady ? (
            <>
              <Button size="sm" variant="ghost" disabled={off} onClick={() => void act("Testing…", () => servers.test(server.id))}>
                Test
              </Button>
              <Button size="sm" variant="ghost" disabled={off} onClick={() => setAsking(true)}>
                Reset
              </Button>
            </>
          ) : null}
        </span>
      </div>
      <div className="flex flex-col gap-1 text-xs">
        {server.sshReady ? (
          <State tone="ok" label="Login" text="Muxo's key is on the server." />
        ) : (
          <State tone="open" label="Login" text="not set up – edit the server and enter the SSH password." />
        )}
        {server.sshReady && <PermissionState permission={server.suspendPermission} via={VIA_LABEL[server.suspendVia]} />}
      </div>
      {busy !== null && (
        <p role="status" className="flex items-center gap-1.5 text-xs text-muted-foreground">
          <LoaderCircle className="h-3.5 w-3.5 animate-spin" aria-hidden />
          {busy}
        </p>
      )}
      {reply && <ReplyLine reply={reply} />}
    </div>
  );
}

type Tone = "ok" | "open" | "missing";

const TONE = {
  ok: { Icon: Check, className: "text-success" },
  open: { Icon: CircleDashed, className: "text-muted-foreground" },
  missing: { Icon: X, className: "text-destructive" },
} as const;

/** One state with symbol and text, never colour alone. */
function State({ tone, label, text }: { tone: Tone; label: string; text: string }) {
  const { Icon, className } = TONE[tone];
  return (
    <span className="flex items-start gap-1.5">
      <Icon className={cn("mt-px h-3.5 w-3.5 shrink-0", className)} aria-hidden />
      <span>
        <span className={cn("font-medium", className)}>{label}:</span>{" "}
        <span className="text-muted-foreground">{text}</span>
      </span>
    </span>
  );
}

function PermissionState({ permission, via }: { permission: SuspendPermission; via: string }) {
  switch (permission) {
    case "ok":
      return <State tone="ok" label="Suspend permission" text="checked – a suspend from Muxo went through." />;
    case "missing":
      return (
        <State
          tone="missing"
          label="Suspend permission"
          text={`missing – the server refused. Add the ${via} rule on the server (guide below), then try Suspend again.`}
        />
      );
    case "unknown":
      return (
        <State
          tone="open"
          label="Suspend permission"
          text="not checked yet – only a suspend from Muxo can check it, since the key may run nothing else."
        />
      );
  }
}

export function ReplyLine({ reply }: { reply: SshReply }) {
  const Icon = reply.ok ? CircleCheck : CircleAlert;
  return (
    <p
      role={reply.ok ? "status" : "alert"}
      className={cn("flex items-start gap-1.5 text-xs select-text", reply.ok ? "text-success" : "text-destructive")}
    >
      <Icon className="mt-px h-3.5 w-3.5 shrink-0" aria-hidden />
      <span className="min-w-0 break-words">{reply.text}</span>
    </p>
  );
}

/** A command to run on the server, with "Copy". */
export function Command({ text }: { text: string }) {
  return (
    <div className="flex items-start gap-1">
      <pre className="min-w-0 flex-1 overflow-x-auto rounded-md bg-muted px-2 py-1.5 font-mono text-2xs whitespace-pre select-text">
        {text}
      </pre>
      <CopyButton text={text} label="Copy the command" className="shrink-0" />
    </div>
  );
}
