import { Moon, Power, Server as ServerIcon, Settings } from "lucide-react";
import { Fragment, useState } from "react";
import type { Server } from "@/bindings";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import type { useServers } from "@/hooks/use-servers";
import { dotClass, OVERALL_LABEL, overallState, STATE_LABEL } from "@/lib/servers";
import { showToast } from "@/lib/toasts";
import { cn } from "@/lib/utils";

/**
 * The header's server button (D50, D51), on every tab: a dot for whether the servers are online
 * and, on click, each server with Wake on LAN and Suspend. Suspend fires at once ("click and
 * fire"); only while files are being written it asks first. Without servers it opens
 * Settings › Servers.
 */
export function ServerMenu({
  servers,
  writing,
  onOpenSettings,
}: {
  servers: ReturnType<typeof useServers>;
  /** Jobs that write the user's files, queued or running (remux, Quick-Edit, audio merge, export). */
  writing: number;
  onOpenSettings: () => void;
}) {
  const [asking, setAsking] = useState<Server | null>(null);
  const list = servers.servers ?? [];
  if (list.length === 0) {
    return (
      <Button size="sm" variant="ghost" title="Add a server in Settings › Servers" onClick={onOpenSettings}>
        <ServerIcon aria-hidden />
        Servers
      </Button>
    );
  }
  const only = list.length === 1 ? list[0] : undefined;
  const overall = overallState(list.map((s) => servers.stateOf(s.id)));
  const status = only ? STATE_LABEL[servers.stateOf(only.id)] : OVERALL_LABEL[overall];

  const wake = async (server: Server) => {
    const problem = await servers.wake(server.id);
    if (problem === null) showToast(`Wake on LAN sent to ${server.name}. It shows as online once it has started.`);
    else showToast(problem, "warning");
  };
  const suspend = async (server: Server) => {
    const outcome = await servers.suspend(server.id);
    if (outcome === "confirmed") showToast(`${server.name} is going to sleep.`);
    else if (outcome === "connectionLost")
      showToast(`Suspend sent to ${server.name}; the connection ended as it fell asleep.`);
    else showToast(outcome, "warning");
  };

  return (
    <>
      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Button size="sm" variant="ghost" title={status}>
            <span className={cn("h-2 w-2 shrink-0 rounded-full", dotClass(overall))} aria-hidden />
            <span className="max-w-40 truncate">{only ? only.name : "Servers"}</span>
            <span className="sr-only">({status})</span>
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end" className="w-72">
          {list.map((server, i) => {
            const state = servers.stateOf(server.id);
            return (
              <Fragment key={server.id}>
                {i > 0 && <DropdownMenuSeparator />}
                <DropdownMenuLabel className="flex items-center gap-2">
                  <span className={cn("h-2 w-2 shrink-0 rounded-full", dotClass(state))} aria-hidden />
                  <span className="min-w-0 flex-1 truncate">{server.name}</span>
                  <span className="shrink-0 text-xs font-normal text-muted-foreground">{STATE_LABEL[state]}</span>
                </DropdownMenuLabel>
                <DropdownMenuItem disabled={state === "online"} onSelect={() => void wake(server)}>
                  <Power aria-hidden />
                  Send Wake on LAN
                </DropdownMenuItem>
                <DropdownMenuItem
                  disabled={!server.sshReady || state !== "online"}
                  onSelect={() => {
                    if (writing > 0) setAsking(server);
                    else void suspend(server);
                  }}
                >
                  <Moon aria-hidden />
                  Suspend
                  {!server.sshReady ? (
                    <span className="ml-auto text-2xs text-muted-foreground">not set up</span>
                  ) : (
                    // Stays clickable: once the rule is on the server, the next suspend checks again.
                    server.suspendPermission === "missing" && (
                      <span className="ml-auto text-2xs text-destructive">permission missing</span>
                    )
                  )}
                </DropdownMenuItem>
              </Fragment>
            );
          })}
          <DropdownMenuSeparator />
          <DropdownMenuItem onSelect={onOpenSettings}>
            <Settings aria-hidden />
            Server settings…
          </DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
      <Dialog open={asking !== null} onOpenChange={(open) => !open && setAsking(null)}>
        <DialogContent className="w-[26rem] gap-2 px-5 pt-4 pb-4">
          {/* Clear of the close button in the corner. */}
          <div className="flex flex-col gap-2 pr-8">
            <DialogTitle>Suspend {asking?.name}?</DialogTitle>
            <DialogDescription>
              {writing === 1 ? "A job that writes files is" : `${writing} jobs that write files are`} running or
              waiting (remux, Quick-Edit, adding audio, saving a subtitle). If they write to {asking?.name}, they fail
              when it falls asleep.
            </DialogDescription>
          </div>
          <div className="mt-2 flex justify-end gap-2">
            <Button size="sm" variant="outline" autoFocus onClick={() => setAsking(null)}>
              Cancel
            </Button>
            <Button
              size="sm"
              variant="destructive"
              onClick={() => {
                const server = asking;
                setAsking(null);
                if (server) void suspend(server);
              }}
            >
              Suspend anyway
            </Button>
          </div>
        </DialogContent>
      </Dialog>
    </>
  );
}
