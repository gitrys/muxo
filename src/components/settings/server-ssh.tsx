import { useState, type FormEvent, type KeyboardEvent } from "react";
import { ChevronDown, ChevronRight, CircleAlert, CircleCheck, KeyRound, LoaderCircle } from "lucide-react";
import type { Server } from "@/bindings";
import { CopyButton } from "@/components/copy-button";
import { Button } from "@/components/ui/button";
import type { SshReply, useServers } from "@/hooks/use-servers";
import { guideSteps, removeKeyCommand } from "@/lib/ssh-guide";
import { cn } from "@/lib/utils";
import { FIELD } from "./settings-form";

type Servers = ReturnType<typeof useServers>;

const VIA_LABEL = { polkit: "polkit", sudo: "sudo" } as const;

/**
 * Suspend by SSH for one server in Settings › Servers (D51): whether it is set up, "Set up…" with
 * the password once, "Test", "Reset", and the guide with the commands to run on the server.
 */
export function ServerSsh({ server, servers, locked }: { server: Server; servers: Servers; locked: boolean }) {
  const [asking, setAsking] = useState<null | "password" | "reset">(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [reply, setReply] = useState<SshReply | null>(null);
  const [guideOpen, setGuideOpen] = useState(false);

  if (server.sshUser === "") {
    return (
      <p className="pl-5 text-xs text-muted-foreground">
        Suspend: enter an SSH user (edit the server) to suspend it from the header.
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
          <Button size="sm" variant="ghost" aria-expanded={guideOpen} onClick={() => setGuideOpen((open) => !open)}>
            {guideOpen ? <ChevronDown aria-hidden /> : <ChevronRight aria-hidden />}
            Guide
          </Button>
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
      {guideOpen && <Guide server={server} servers={servers} disabled={off} onReply={setReply} />}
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

function ReplyLine({ reply }: { reply: SshReply }) {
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

function Command({ text }: { text: string }) {
  return (
    <div className="flex items-start gap-1">
      <pre className="min-w-0 flex-1 overflow-x-auto rounded-md bg-muted px-2 py-1.5 font-mono text-2xs whitespace-pre select-text">
        {text}
      </pre>
      <CopyButton text={text} className="shrink-0" />
    </div>
  );
}

/** The steps on the server and in Muxo, then the ways without a password and back. */
function Guide({
  server,
  servers,
  disabled,
  onReply,
}: {
  server: Server;
  servers: Servers;
  disabled: boolean;
  onReply: (reply: SshReply | null) => void;
}) {
  const [line, setLine] = useState<string | null>(null);
  const [checking, setChecking] = useState(false);
  return (
    <div className="flex flex-col gap-3 rounded-md border bg-background px-3 py-3">
      <ol className="flex flex-col gap-3">
        {guideSteps(server).map((step, i) => (
          <li key={step.title} className="flex flex-col gap-1">
            <span className="text-xs font-medium">
              {i + 1}. {step.title}
            </span>
            <span className="text-xs text-muted-foreground">{step.text}</span>
            {step.command && <Command text={step.command} />}
          </li>
        ))}
      </ol>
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
            disabled={disabled}
            onClick={async () => {
              const result = await servers.keyLine(server.id);
              if (result.ok) setLine(result.text);
              else onReply(result);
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
              disabled={disabled || checking || server.sshReady}
              onClick={async () => {
                setChecking(true);
                onReply(null);
                onReply(await servers.confirm(server.id));
                setChecking(false);
              }}
            >
              {checking ? "Checking…" : server.sshReady ? "Checked" : "Check"}
            </Button>
          </>
        )}
      </div>
      <div className="flex flex-col gap-1 border-t pt-3">
        <span className="text-xs font-medium">Remove Muxo&apos;s key from the server</span>
        <span className="text-xs text-muted-foreground">
          &quot;Reset&quot; only forgets the key in Muxo. On the server, this removes its line:
        </span>
        <Command text={removeKeyCommand(server.id)} />
      </div>
    </div>
  );
}
