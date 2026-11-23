import { Moon, Power, Server as ServerIcon, Settings } from "lucide-react";
import { Fragment } from "react";
import { Button } from "@/components/ui/button";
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
 * The header's server button (D50), on every tab: a dot for whether the servers are online and,
 * on click, each server with Wake on LAN. Suspend follows with plan 2b. Without servers it opens
 * Settings › Servers.
 */
export function ServerMenu({
  servers,
  onOpenSettings,
}: {
  servers: ReturnType<typeof useServers>;
  onOpenSettings: () => void;
}) {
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

  const wake = async (id: number, name: string) => {
    const problem = await servers.wake(id);
    if (problem === null) showToast(`Wake on LAN sent to ${name}. It shows as online once it has started.`);
    else showToast(problem, "warning");
  };

  return (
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
              <DropdownMenuItem disabled={state === "online"} onSelect={() => void wake(server.id, server.name)}>
                <Power aria-hidden />
                Send Wake on LAN
              </DropdownMenuItem>
              <DropdownMenuItem disabled>
                <Moon aria-hidden />
                Suspend
                <span className="ml-auto text-2xs text-muted-foreground">not set up yet</span>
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
  );
}
