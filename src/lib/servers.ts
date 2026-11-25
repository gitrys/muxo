import { NEW_SERVER as BACKEND_NEW_SERVER, type ServerInput, type ServerState, type ServerStatus } from "@/bindings";

/** A new server in the settings starts with the usual broadcast and ports (D50), as the backend says (D87). */
export const NEW_SERVER: ServerInput = { ...BACKEND_NEW_SERVER };

/** What the header button's dot says about all servers together. */
export type OverallState = "none" | "checking" | "online" | "offline" | "mixed";

export function overallState(states: ServerState[]): OverallState {
  if (states.length === 0) return "none";
  if (states.includes("checking")) return "checking";
  if (states.every((s) => s === "online")) return "online";
  if (states.every((s) => s === "offline")) return "offline";
  return "mixed";
}

export const STATE_LABEL: Record<ServerState, string> = {
  checking: "Checking…",
  online: "Online",
  offline: "Offline",
};

export const OVERALL_LABEL: Record<OverallState, string> = {
  none: "No servers",
  checking: "Checking…",
  online: "All online",
  offline: "All offline",
  mixed: "Some online",
};

/** The colour of a status dot; the state is always also given as text. */
export function dotClass(state: ServerState | OverallState): string {
  switch (state) {
    case "online":
      return "bg-success";
    case "mixed":
      return "bg-warning";
    case "checking":
      return "bg-muted-foreground/40";
    default:
      return "bg-muted-foreground/60";
  }
}

export function statusMap(statuses: ServerStatus[]): Map<number, ServerState> {
  return new Map(statuses.map((s) => [s.id, s.state]));
}
