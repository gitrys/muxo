import { useState, type FormEvent, type KeyboardEvent } from "react";
import { CircleAlert, CircleCheck, KeyRound, LoaderCircle } from "lucide-react";
import type { Server } from "@/bindings";
import { CopyButton } from "@/components/copy-button";
import { Button } from "@/components/ui/button";
import type { SshReply, useServers } from "@/hooks/use-servers";
import { cn } from "@/lib/utils";
import { FIELD } from "./settings-form";

type Servers = ReturnType<typeof useServers>;

const VIA_LABEL = { polkit: "polkit", sudo: "sudo" } as const;

/**
 * Suspend by SSH for one server in Settings › Servers (D51): whether it is set up, "Set up…" with
 * the password once, "Test" and "Reset". The guide stands beside the list (`server-guide.tsx`).
 */
export function ServerSsh({ server, servers, locked }: { server: Server; servers: Servers; locked: boolean }) {
  const [asking, setAsking] = useState<null | "password" | "reset">(null);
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
        <span className={server.sshReady ? "text-success" : "text-muted-foreground"}>
          {server.sshReady ? "Ready" : "Not set up"}
        </span>
        <span className="min-w-0 truncate text-muted-foreground select-text">
          · {server.sshUser}@{server.address}:{server.sshPort} · via {VIA_LABEL[server.suspendVia]}
        </span>
        <span className="ml-auto flex shrink-0 items-center gap-1">
          {asking === "reset" ? (
            <span role="group" aria-label={`Forget Muxo's key for ${server.name}?`} className="flex items-center gap-2">
              <span className="text-muted-foreground">Forget Muxo&apos;s key for {server.name}?</span>
              <Button
                size="sm"
                variant="destructive"
                autoFocus
                onClick={() => {
                  setAsking(null);
                  setReply(null);
                  void servers.reset(server.id);
                }}
              >
                Reset
              </Button>
              <Button size="sm" variant="ghost" onClick={() => setAsking(null)}>
                Cancel
              </Button>
            </span>
          ) : server.sshReady ? (
            <>
              <Button size="sm" variant="ghost" disabled={off} onClick={() => void act("Testing…", () => servers.test(server.id))}>
                Test
              </Button>
              <Button size="sm" variant="ghost" disabled={off} onClick={() => setAsking("reset")}>
                Reset
              </Button>
            </>
          ) : (
            <Button size="sm" variant="outline" disabled={off || asking === "password"} onClick={() => setAsking("password")}>
              Set up…
            </Button>
          )}
        </span>
      </div>
      {asking === "password" && (
        <PasswordForm
          server={server}
          busy={busy !== null}
          onCancel={() => setAsking(null)}
          onSetUp={async (password) => {
            const result = await act("Setting up… (logging in and adding Muxo's key)", () =>
              servers.setUp(server.id, password),
            );
            if (result.ok) setAsking(null);
          }}
        />
      )}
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

function PasswordForm({
  server,
  busy,
  onSetUp,
  onCancel,
}: {
  server: Server;
  busy: boolean;
  onSetUp: (password: string) => Promise<void>;
  onCancel: () => void;
}) {
  const [password, setPassword] = useState("");
  const submit = (event: FormEvent) => {
    event.preventDefault();
    if (password !== "") void onSetUp(password);
  };
  const escape = (event: KeyboardEvent) => {
    if (event.key === "Escape") {
      event.stopPropagation();
      onCancel();
    }
  };
  const id = `ssh-password-${server.id}`;
  return (
    <form onSubmit={submit} onKeyDown={escape} className="flex flex-col gap-1.5">
      <label htmlFor={id} className="text-xs font-medium">
        Password of {server.sshUser} on {server.name}
      </label>
      <span className="flex flex-wrap items-center gap-2">
        <input
          id={id}
          type="password"
          autoComplete="off"
          autoFocus
          className={cn(FIELD, "w-56")}
          value={password}
          disabled={busy}
          onChange={(e) => setPassword(e.target.value)}
        />
        <Button type="submit" size="sm" disabled={busy || password === ""}>
          Set up
        </Button>
        <Button size="sm" variant="ghost" onClick={onCancel}>
          Cancel
        </Button>
      </span>
      <span className="text-2xs text-muted-foreground">
        Used once to add Muxo&apos;s key, which may only suspend. Muxo does not keep the password.
      </span>
    </form>
  );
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
      <CopyButton text={text} className="shrink-0" />
    </div>
  );
}
