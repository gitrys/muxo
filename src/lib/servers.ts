import {
  NEW_SERVER as BACKEND_NEW_SERVER,
  type KeepOnTime,
  type ServerInput,
  type ServerState,
  type ServerStatus,
} from "@/bindings";

/** A new server in the settings starts with the usual broadcast and ports (D50), as the backend says (D87). */
export const NEW_SERVER: ServerInput = { ...BACKEND_NEW_SERVER, keepOn: [] };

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

/** The days of a keep-on time (D165), 1 = Monday, as the backend counts them. */
export const WEEK_DAYS: { day: number; short: string; name: string }[] = [
  { day: 1, short: "Mon", name: "Monday" },
  { day: 2, short: "Tue", name: "Tuesday" },
  { day: 3, short: "Wed", name: "Wednesday" },
  { day: 4, short: "Thu", name: "Thursday" },
  { day: 5, short: "Fri", name: "Friday" },
  { day: 6, short: "Sat", name: "Saturday" },
  { day: 7, short: "Sun", name: "Sunday" },
];

/** The keep-on times a server may have; the backend refuses more. */
export const MAX_KEEP_ON_TIMES = 20;

/** What "Add a time" starts with: Monday 02:00–06:00, a common backup window, for the user to change. */
export const NEW_KEEP_ON: KeepOnTime = { days: [1], from: 120, to: 360 };

/** "02:05" for 125 minutes after midnight. */
export function clockOf(minutes: number): string {
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${pad(Math.floor(minutes / 60))}:${pad(minutes % 60)}`;
}

/** Minutes after midnight of "HH:MM" from a time field; null for anything else (a cleared field). */
export function minutesOf(clock: string): number | null {
  const match = /^(\d{2}):(\d{2})$/.exec(clock);
  if (match === null) return null;
  const hours = Number(match[1]);
  const minutes = Number(match[2]);
  return hours < 24 && minutes < 60 ? hours * 60 + minutes : null;
}

/** The days with `day` switched, in order. */
export function toggleDay(days: number[], day: number): number[] {
  return days.includes(day) ? days.filter((d) => d !== day) : [...days, day].sort((a, b) => a - b);
}

/** E.g. "Mon 02:00–06:00" or "Mon, Thu 23:00–01:00", as the backend words it. */
export function keepOnLabel(time: KeepOnTime): string {
  const days = WEEK_DAYS.filter((d) => time.days.includes(d.day)).map((d) => d.short);
  return `${days.join(", ")} ${clockOf(time.from)}–${clockOf(time.to)}`;
}
