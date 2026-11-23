import { useId, useState, type FormEvent, type KeyboardEvent, type ReactNode } from "react";
import { CircleAlert, LoaderCircle, Pencil, Plus, Trash2 } from "lucide-react";
import type { Server, ServerInput, SuspendVia } from "@/bindings";
import { Button } from "@/components/ui/button";
import type { useServers } from "@/hooks/use-servers";
import { dotClass, NEW_SERVER, STATE_LABEL } from "@/lib/servers";
import { cn } from "@/lib/utils";
import { ServerGuide } from "./server-guide";
import { ServerSsh } from "./server-ssh";
import { FIELD, NumberField, SegmentedControl, SettingsSection } from "./settings-form";

const SUSPEND_VIA: { value: SuspendVia; label: string }[] = [
  { value: "polkit", label: "polkit" },
  { value: "sudo", label: "sudo" },
];

type Servers = ReturnType<typeof useServers>;

/** Which row is open: none, the new server, or the server with this id. */
type Editing = null | "new" | number;

/**
 * Settings › Servers (D50, D51): the servers to wake by Wake on LAN, to watch in the header and to
 * suspend by SSH, saved on each change; beside them (below on narrow windows) the setup guide for
 * suspend, for the chosen server (the first until another is clicked).
 */
export function ServersSettings({ servers }: { servers: Servers }) {
  const [editing, setEditing] = useState<Editing>(null);
  const [chosenId, setChosenId] = useState<number | null>(null);
  const list = servers.servers;

  if (list === null) {
    return servers.error ? (
      <ErrorLine message={servers.error} />
    ) : (
      <p className="flex items-center gap-2 text-sm text-muted-foreground">
        <LoaderCircle className="h-4 w-4 animate-spin" aria-hidden />
        Reading the servers…
      </p>
    );
  }

  const chosen = list.find((s) => s.id === chosenId) ?? list[0] ?? null;
  const save = async (input: ServerInput) => {
    const saved = editing === "new" ? await servers.add(input) : await servers.update(editing ?? 0, input);
    if (saved) setEditing(null);
  };

  return (
    <div className="grid items-start gap-6 xl:grid-cols-[minmax(0,1fr)_28rem]">
      <div className="flex min-w-0 flex-col gap-6">
        <SettingsSection
          title="Servers"
          actions={
            <Button size="sm" variant="ghost" disabled={editing !== null} onClick={() => setEditing("new")}>
              <Plus aria-hidden />
              Add server
            </Button>
          }
        >
          {list.length === 0 && editing !== "new" && (
            <p className="py-3 text-sm text-muted-foreground">
              No servers yet. Add one to wake it by Wake on LAN and see in the header whether it is online.
            </p>
          )}
          {list.map((server) =>
            editing === server.id ? (
              <ServerForm
                key={server.id}
                title={`Edit ${server.name}`}
                initial={server}
                busy={servers.busy}
                error={servers.error}
                onSave={save}
                onCancel={() => setEditing(null)}
              />
            ) : (
              <ServerRow
                key={server.id}
                server={server}
                servers={servers}
                locked={editing !== null}
                chosen={list.length > 1 && server.id === chosen?.id}
                onChoose={() => setChosenId(server.id)}
                onEdit={() => setEditing(server.id)}
              />
            ),
          )}
          {editing === "new" && (
            <ServerForm
              title="New server"
              initial={NEW_SERVER}
              busy={servers.busy}
              error={servers.error}
              onSave={save}
              onCancel={() => setEditing(null)}
            />
          )}
        </SettingsSection>
        {editing === null && servers.error && <ErrorLine message={servers.error} />}
        {servers.statusError && <ErrorLine message={servers.statusError} />}
        <p className="text-xs text-muted-foreground">
          A server counts as online when it accepts a connection on its check port (22 is SSH; 445 is Windows file
          sharing). Muxo checks every 15 seconds, and every few seconds after Wake on LAN.
        </p>
      </div>
    <ServerGuide server={chosen} servers={servers} />
    </div>
  );
}

function ServerRow({
  server,
  servers,
  locked,
  chosen,
  onChoose,
  onEdit,
}: {
  server: Server;
  servers: Servers;
  /** Another row is being edited. */
  locked: boolean;
  /** The guide beside the list is for this server (marked only with several servers). */
  chosen: boolean;
  onChoose: () => void;
  onEdit: () => void;
}) {
  const [asking, setAsking] = useState(false);
  const state = servers.stateOf(server.id);
  return (
    <div className="flex flex-col gap-2 py-3">
      <div className="flex min-w-0 items-center gap-3">
        <button
          type="button"
          aria-pressed={chosen}
          title={`Show the setup guide for ${server.name}`}
          onClick={onChoose}
          className={cn(
            "-mx-1.5 flex min-w-0 flex-1 items-center gap-3 rounded-md px-1.5 py-1 text-left hover:bg-accent focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring",
            chosen && "bg-accent",
          )}
        >
          <span className={cn("h-2 w-2 shrink-0 rounded-full", dotClass(state))} aria-hidden />
          <span className="flex min-w-0 flex-1 flex-col gap-0.5">
            <span className="truncate text-sm font-medium">{server.name}</span>
            <span className="truncate text-xs text-muted-foreground">
              {server.address} · port {server.checkPort} · {server.mac}
            </span>
          </span>
        </button>
        <span className="shrink-0 text-xs text-muted-foreground">{STATE_LABEL[state]}</span>
        {asking ? (
          <span role="group" aria-label={`Remove ${server.name}?`} className="flex shrink-0 items-center gap-2">
            <span className="text-xs text-muted-foreground">Remove {server.name}?</span>
            <Button
              size="sm"
              variant="destructive"
              autoFocus
              disabled={servers.busy}
              onClick={() => void servers.remove(server.id)}
            >
              Remove
            </Button>
            <Button size="sm" variant="ghost" onClick={() => setAsking(false)}>
              Cancel
            </Button>
          </span>
        ) : (
          <span className="flex shrink-0 items-center gap-1">
            <Button size="icon-sm" variant="ghost" aria-label={`Edit ${server.name}`} disabled={locked} onClick={onEdit}>
              <Pencil aria-hidden />
            </Button>
            <Button
              size="icon-sm"
              variant="ghost"
              aria-label={`Remove ${server.name}`}
              disabled={locked}
              onClick={() => setAsking(true)}
            >
              <Trash2 aria-hidden />
            </Button>
          </span>
        )}
      </div>
      <ServerSsh server={server} servers={servers} locked={locked} />
    </div>
  );
}

const PORT_MAX = 65535;

function ServerForm({
  title,
  initial,
  busy,
  error,
  onSave,
  onCancel,
}: {
  title: string;
  initial: ServerInput;
  busy: boolean;
  /** What the backend refused, e.g. a MAC address it cannot read. */
  error: string | null;
  onSave: (input: ServerInput) => Promise<void>;
  onCancel: () => void;
}) {
  const [draft, setDraft] = useState<ServerInput>({
    name: initial.name,
    address: initial.address,
    mac: initial.mac,
    broadcast: initial.broadcast,
    wolPort: initial.wolPort,
    checkPort: initial.checkPort,
    sshUser: initial.sshUser,
    sshPort: initial.sshPort,
    suspendVia: initial.suspendVia,
  });
  // Ports beyond 65535 cannot be sent at all; everything else the backend checks and explains.
  const [portError, setPortError] = useState<string | null>(null);
  const set = (field: keyof ServerInput) => (value: string | number) => setDraft((d) => ({ ...d, [field]: value }));

  const submit = (event: FormEvent) => {
    event.preventDefault();
    const badPort = [draft.wolPort, draft.checkPort, draft.sshPort].some((p) => p < 1 || p > PORT_MAX);
    setPortError(badPort ? `Ports are numbers from 1 to ${PORT_MAX}.` : null);
    if (!badPort) void onSave(draft);
  };
  const escape = (event: KeyboardEvent) => {
    if (event.key === "Escape") {
      event.stopPropagation();
      onCancel();
    }
  };
  const shown = portError ?? error;
  // Another host, user, port or way to suspend needs a new setup (D51): said before saving.
  const voidsSetUp =
    "sshReady" in initial &&
    initial.sshReady === true &&
    (draft.address.trim() !== initial.address ||
      draft.sshUser.trim() !== initial.sshUser ||
      draft.sshPort !== initial.sshPort ||
      draft.suspendVia !== initial.suspendVia);

  return (
    <form onSubmit={submit} onKeyDown={escape} aria-label={title} className="flex flex-col gap-3 py-3">
      <span className="text-sm font-medium">{title}</span>
      <div className="grid grid-cols-[repeat(auto-fill,minmax(14rem,1fr))] gap-x-4 gap-y-2.5">
        <Field label="Name" hint="Shown in the header">
          {(id) => (
            <input
              id={id}
              className={FIELD}
              autoFocus
              value={draft.name}
              placeholder="NAS"
              onChange={(e) => set("name")(e.target.value)}
            />
          )}
        </Field>
        <Field label="Address" hint="Host name or IP address">
          {(id) => (
            <input
              id={id}
              className={FIELD}
              value={draft.address}
              placeholder="nas.local or 192.168.1.10"
              onChange={(e) => set("address")(e.target.value)}
            />
          )}
        </Field>
        <Field label="MAC address" hint="Of the network card that wakes the server">
          {(id) => (
            <input
              id={id}
              className={cn(FIELD, "font-mono")}
              value={draft.mac}
              placeholder="AA:BB:CC:DD:EE:FF"
              onChange={(e) => set("mac")(e.target.value)}
            />
          )}
        </Field>
        <Field label="Broadcast address" hint="Usually 255.255.255.255">
          {(id) => (
            <input
              id={id}
              className={FIELD}
              value={draft.broadcast}
              onChange={(e) => set("broadcast")(e.target.value)}
            />
          )}
        </Field>
        <Field label="Ports" hint="Wake on LAN (usually 9) and the check for online (22 for SSH)">
          {
            <span className="flex items-center gap-2 text-xs whitespace-nowrap text-muted-foreground">
              Wake on LAN
              <NumberField
                value={draft.wolPort}
                label="Wake-on-LAN port"
                maxLength={5}
                disabled={busy}
                onChange={set("wolPort")}
              />
              Check
              <NumberField
                value={draft.checkPort}
                label="Check port"
                maxLength={5}
                disabled={busy}
                onChange={set("checkPort")}
              />
            </span>
          }
        </Field>
        <Field label="SSH user" hint="To suspend by SSH; empty if not wanted">
          {(id) => (
            <input
              id={id}
              className={FIELD}
              value={draft.sshUser}
              placeholder="e.g. media"
              autoComplete="off"
              onChange={(e) => set("sshUser")(e.target.value)}
            />
          )}
        </Field>
        <Field label="SSH" hint="Port, and what gives the right to suspend (polkit is recommended)">
          {
            <span className="flex items-center gap-2 text-xs whitespace-nowrap text-muted-foreground">
              Port
              <NumberField value={draft.sshPort} label="SSH port" maxLength={5} disabled={busy} onChange={set("sshPort")} />
              <SegmentedControl
                value={draft.suspendVia}
                options={SUSPEND_VIA}
                label="Suspend via"
                disabled={busy}
                onChange={set("suspendVia")}
              />
            </span>
          }
        </Field>
      </div>
      {voidsSetUp && (
        <p className="text-xs text-warning">
          Saving this changes where or how Muxo suspends the server: set up suspend again afterwards.
        </p>
      )}
      {shown && <ErrorLine message={shown} />}
      <div className="flex items-center gap-2">
        <Button type="submit" size="sm" disabled={busy}>
          {busy ? "Saving…" : "Save"}
        </Button>
        <Button size="sm" variant="ghost" onClick={onCancel}>
          Cancel
        </Button>
      </div>
    </form>
  );
}

/** A labelled field; children that take the id get a `label` for it, others name themselves. */
function Field({
  label,
  hint,
  children,
}: {
  label: string;
  hint: string;
  children: ReactNode | ((id: string) => ReactNode);
}) {
  const id = useId();
  return (
    <div className="flex min-w-0 flex-col gap-1">
      {typeof children === "function" ? (
        <label htmlFor={id} className="text-xs font-medium">
          {label}
        </label>
      ) : (
        <span className="text-xs font-medium">{label}</span>
      )}
      {typeof children === "function" ? children(id) : children}
      <span className="text-2xs text-muted-foreground">{hint}</span>
    </div>
  );
}

function ErrorLine({ message }: { message: string }) {
  return (
    <p role="alert" className="flex items-center gap-1.5 text-xs text-destructive select-text">
      <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
      {message}
    </p>
  );
}
