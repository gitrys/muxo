import { useId, useState, type FormEvent, type KeyboardEvent, type ReactNode } from "react";
import { LoaderCircle, Pencil, Plus, Trash2, X } from "lucide-react";
import { commands, type KeepOnTime, type Server, type ServerInput, type SuspendVia } from "@/bindings";
import { ErrorLine } from "@/components/error-line";
import { Button } from "@/components/ui/button";
import { useBackendValue } from "@/hooks/use-backend-value";
import { useHostKeyQuestion } from "@/hooks/use-host-key-question";
import type { useServers } from "@/hooks/use-servers";
import { SERVER_LIST } from "@/lib/navigation";
import {
  clockOf,
  dotClass,
  MAX_KEEP_ON_TIMES,
  minutesOf,
  NEW_KEEP_ON,
  NEW_SERVER,
  STATE_LABEL,
  toggleDay,
  WEEK_DAYS,
} from "@/lib/servers";
import { showToast } from "@/lib/toasts";
import { cn } from "@/lib/utils";
import { HostKeyDialog } from "./host-key-dialog";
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
 * suspend by SSH, saved on each change. A password entered in the form sets up suspend right after
 * saving, in the same step. Below the list the setup guide for the chosen server (the first until
 * another is clicked).
 */
export function ServersSettings({ servers, confirmRemoval }: { servers: Servers; confirmRemoval: boolean }) {
  const [editing, setEditing] = useState<Editing>(null);
  const [chosenId, setChosenId] = useState<number | null>(null);
  // Setting up suspend after a save: running, or why it failed (the server is saved then).
  const [settingUp, setSettingUp] = useState(false);
  const [setUpError, setSetUpError] = useState<string | null>(null);
  // Whether the guide is open; the backend keeps it for the next start (open until folded in).
  const guide = useBackendValue(commands.serverGuideOpen, "The guide's state");
  const guideOpen = guide.value ?? true;
  const setGuideOpen = (open: boolean) => void guide.save(() => commands.setServerGuideOpen(open));
  const { question, askHostKey } = useHostKeyQuestion();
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
  const edit = (next: Editing) => {
    setSetUpError(null);
    setEditing(next);
  };
  /** Saves the server, then sets up suspend with `password` when one was entered (D51). */
  const save = async (input: ServerInput, password: string) => {
    setSetUpError(null);
    const id =
      editing === "new"
        ? await servers.add(input)
        : editing !== null && (await servers.update(editing, input))
          ? editing
          : null;
    if (id === null) return;
    if (password !== "") {
      // From now on the form edits the saved server, so a second try updates it.
      setEditing(id);
      setSettingUp(true);
      const host = await askHostKey({ ...input, id, name: input.name.trim() });
      const reply = host.ok ? await servers.setUp(id, password, host.confirmed) : host;
      setSettingUp(false);
      if (!reply.ok) {
        setSetUpError(`Saved, but suspend is not set up: ${reply.text}`);
        return;
      }
      showToast(`Suspend is set up for ${input.name.trim()}.`);
    }
    setEditing(null);
  };

  const formProps = {
    busy: servers.busy || settingUp,
    settingUp,
    error: setUpError ?? servers.error,
    onSave: save,
    onCancel: () => edit(null),
  };
  return (
    <div className="flex min-w-0 flex-col gap-6">
      <SettingsSection
        id={SERVER_LIST}
        title="Servers"
        actions={
          <Button size="sm" variant="ghost" disabled={editing !== null} onClick={() => edit("new")}>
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
            <ServerForm key={server.id} title={`Edit ${server.name}`} initial={server} {...formProps} />
          ) : (
            <ServerRow
              key={server.id}
              server={server}
              servers={servers}
              confirmRemoval={confirmRemoval}
              locked={editing !== null}
              chosen={list.length > 1 && server.id === chosen?.id}
              // Choosing a server is asking for its guide: a folded guide opens.
              onChoose={() => {
                setChosenId(server.id);
                if (!guideOpen) setGuideOpen(true);
              }}
              onEdit={() => edit(server.id)}
            />
          ),
        )}
        {editing === "new" && (
          <ServerForm title="New server" initial={NEW_SERVER} {...formProps} />
        )}
      </SettingsSection>
      {editing === null && servers.error && <ErrorLine message={servers.error} />}
      {servers.statusError && <ErrorLine message={servers.statusError} />}
      <p className="text-xs text-muted-foreground">
        A server counts as online when it accepts a connection on its check port (22 is SSH; 445 is Windows file
        sharing). Muxo checks every 15 seconds, and every few seconds after Wake on LAN.
      </p>
      <ServerGuide server={chosen} servers={servers} open={guideOpen} onOpenChange={setGuideOpen} error={guide.error} />
      {question && <HostKeyDialog {...question} />}
    </div>
  );
}

function ServerRow({
  server,
  servers,
  confirmRemoval,
  locked,
  chosen,
  onChoose,
  onEdit,
}: {
  server: Server;
  servers: Servers;
  /** The trash button asks in the row first (D118). */
  confirmRemoval: boolean;
  /** Another row is being edited. */
  locked: boolean;
  /** The guide below the list is for this server (marked only with several servers). */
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
              // Asks in the row while "Ask before removing" is on (D118).
              onClick={() => (confirmRemoval ? setAsking(true) : void servers.remove(server.id))}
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
  settingUp,
  error,
  onSave,
  onCancel,
}: {
  title: string;
  initial: ServerInput | Server;
  busy: boolean;
  /** Suspend is being set up after the save. */
  settingUp: boolean;
  /** What the backend refused, e.g. a MAC address it cannot read, or why the setup failed. */
  error: string | null;
  onSave: (input: ServerInput, password: string) => Promise<void>;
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
    keepOn: initial.keepOn,
  });
  // Used once for the setup and dropped with the form; never kept anywhere (D51).
  const [password, setPassword] = useState("");
  // Ports beyond 65535 cannot be sent at all, and a password needs a user; everything else the
  // backend checks and explains.
  const [formError, setFormError] = useState<string | null>(null);
  const ready = "sshReady" in initial && initial.sshReady;
  const set = (field: keyof ServerInput) => (value: string | number) => setDraft((d) => ({ ...d, [field]: value }));

  const submit = (event: FormEvent) => {
    event.preventDefault();
    const badPort = [draft.wolPort, draft.checkPort, draft.sshPort].some((p) => p < 1 || p > PORT_MAX);
    const userMissing = password !== "" && draft.sshUser.trim() === "";
    const problem = badPort
      ? `Ports are numbers from 1 to ${PORT_MAX}.`
      : userMissing
        ? "Enter the SSH user the password belongs to."
        : null;
    setFormError(problem);
    if (problem === null) void onSave(draft, password);
  };
  const escape = (event: KeyboardEvent) => {
    if (event.key === "Escape") {
      event.stopPropagation();
      onCancel();
    }
  };
  const shown = formError ?? error;
  // Another host, user, port or way to suspend needs a new setup (D51): said before saving.
  const voidsSetUp =
    ready &&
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
        <Field
          label="Broadcast address"
          hint="Usually 255.255.255.255. With several network adapters (VPN, WSL), the broadcast of your network, e.g. 192.168.178.255, is the safer choice."
        >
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
        <Field
          label="SSH password"
          hint={
            ready && !voidsSetUp
              ? "Suspend is set up. Leave empty to keep it."
              : "Only to set up suspend: used once, Muxo does not keep it."
          }
        >
          {(id) => (
            <input
              id={id}
              type="password"
              className={FIELD}
              value={password}
              autoComplete="off"
              disabled={busy}
              onChange={(e) => setPassword(e.target.value)}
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
      <KeepOnEditor
        times={draft.keepOn}
        disabled={busy}
        onChange={(keepOn) => setDraft((d) => ({ ...d, keepOn }))}
      />
      {voidsSetUp && (
        <p className="text-xs text-warning">
          This changes where or how Muxo suspends the server: enter the SSH password to set it up again.
        </p>
      )}
      {shown && <ErrorLine message={shown} />}
      <div className="flex items-center gap-2">
        <Button type="submit" size="sm" disabled={busy}>
          {settingUp ? "Setting up suspend…" : busy ? "Saving…" : "Save"}
        </Button>
        <Button size="sm" variant="ghost" onClick={onCancel}>
          Cancel
        </Button>
      </div>
    </form>
  );
}

/**
 * The times Muxo does not put the server to sleep after the jobs (D165), e.g. while its backup
 * runs: days as toggle buttons, from and to as time fields. Checked by the backend on save.
 */
function KeepOnEditor({
  times,
  disabled,
  onChange,
}: {
  times: KeepOnTime[];
  disabled: boolean;
  onChange: (times: KeepOnTime[]) => void;
}) {
  const change = (index: number, next: Partial<KeepOnTime>) =>
    onChange(times.map((time, i) => (i === index ? { ...time, ...next } : time)));
  return (
    <div role="group" aria-label="Keep on after the jobs" className="flex flex-col gap-1.5">
      <span className="text-xs font-medium">Keep on after the jobs</span>
      <span className="text-2xs text-muted-foreground">
        In these times Muxo does not put this server to sleep after the jobs, e.g. while its backup runs. A clicked
        Suspend still works. Times are this PC&apos;s local time; an end before the start runs past midnight.
      </span>
      {times.map((time, index) => (
        <div key={index} className="flex flex-wrap items-center gap-2 text-xs text-muted-foreground">
          <span className="inline-flex rounded-lg bg-muted p-0.5">
            {WEEK_DAYS.map((d) => {
              const on = time.days.includes(d.day);
              return (
                <button
                  key={d.day}
                  type="button"
                  aria-pressed={on}
                  aria-label={d.name}
                  title={d.name}
                  disabled={disabled}
                  className={cn(
                    "rounded-md px-1.5 py-0.5 text-xs focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-hidden disabled:opacity-50",
                    on ? "bg-background text-foreground shadow-sm" : "text-muted-foreground hover:text-foreground",
                  )}
                  onClick={() => change(index, { days: toggleDay(time.days, d.day) })}
                >
                  {d.short}
                </button>
              );
            })}
          </span>
          <label className="flex items-center gap-1.5">
            From
            <input
              type="time"
              className={FIELD}
              value={clockOf(time.from)}
              disabled={disabled}
              onChange={(e) => {
                const from = minutesOf(e.target.value);
                if (from !== null) change(index, { from });
              }}
            />
          </label>
          <label className="flex items-center gap-1.5">
            to
            <input
              type="time"
              className={FIELD}
              value={clockOf(time.to)}
              disabled={disabled}
              onChange={(e) => {
                const to = minutesOf(e.target.value);
                if (to !== null) change(index, { to });
              }}
            />
          </label>
          <Button
            size="icon-sm"
            variant="ghost"
            aria-label="Remove this keep-on time"
            title="Remove this keep-on time"
            disabled={disabled}
            onClick={() => onChange(times.filter((_, i) => i !== index))}
          >
            <X aria-hidden />
          </Button>
        </div>
      ))}
      <div>
        <Button
          size="sm"
          variant="outline"
          disabled={disabled || times.length >= MAX_KEEP_ON_TIMES}
          onClick={() => onChange([...times, NEW_KEEP_ON])}
        >
          <Plus aria-hidden />
          Add a time
        </Button>
      </div>
    </div>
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
