import type { AfterJobs, Offer, PowerOffers, Server } from "@/bindings";

/** The choices of Settings › Power › "When all jobs are done" (D134), in their order. */
export const AFTER_JOBS_CHOICES: { value: AfterJobs; label: string }[] = [
  { value: "nothing", label: "Nothing" },
  { value: "shutDown", label: "Shut down" },
  { value: "hibernate", label: "Hibernate" },
  { value: "sleep", label: "Sleep" },
];

/** The action as a button, e.g. "Shut down now". */
export function afterJobsLabel(action: AfterJobs): string {
  return AFTER_JOBS_CHOICES.find((choice) => choice.value === action)?.label ?? action;
}

/**
 * The countdown's title, e.g. "Shutting down in 42 s"; with a server (D162) "NAS goes to sleep in
 * 42 s, then the PC shuts down".
 */
export function countdownTitle(action: AfterJobs, seconds: number, server: string | null = null): string {
  if (server === null) {
    const doing =
      action === "shutDown" ? "Shutting down" : action === "hibernate" ? "Hibernating" : "Going to sleep";
    return `${doing} in ${seconds} s`;
  }
  const title = `${server} goes to sleep in ${seconds} s`;
  if (action === "nothing") return title;
  const pc =
    action === "shutDown" ? "the PC shuts down" : action === "hibernate" ? "the PC hibernates" : "the PC goes to sleep";
  return `${title}, then ${pc}`;
}

/** The button that skips the countdown, e.g. "Shut down now", "Sleep NAS now" or "Do both now". */
export function nowLabel(action: AfterJobs, server: string | null): string {
  if (server === null) return `${afterJobsLabel(action)} now`;
  return action === "nothing" ? `Sleep ${server} now` : "Do both now";
}

/** What the footer's button says after "Then:", e.g. "nothing", "Shut down" or "sleep NAS · Shut down". */
export function afterJobsSummary(action: AfterJobs, server: string | null): string {
  const parts = [server === null ? null : `sleep ${server}`, action === "nothing" ? null : afterJobsLabel(action)];
  const chosen = parts.filter((part) => part !== null);
  return chosen.length === 0 ? "nothing" : chosen.join(" · ");
}

/** Shown wherever a server is chosen to sleep after the jobs (D162): Muxo cannot know who uses it. */
export const SERVER_SLEEP_HINT = "Only if nobody else is using it and no backup is running on it.";

/** The name of server `id` for the action after the jobs; a stand-in when it is gone. */
export function serverName(servers: readonly Server[] | null, id: number | null): string | null {
  if (id === null) return null;
  return servers?.find((server) => server.id === id)?.name ?? `server ${id}`;
}

/**
 * Why the chosen server will not go to sleep after the jobs (D162): gone, or suspend not set up;
 * null when it can, or before the servers are read.
 */
export function serverNote(servers: readonly Server[] | null, id: number | null): string | null {
  if (id === null || servers === null) return null;
  const server = servers.find((s) => s.id === id);
  if (server === undefined) return "This server no longer exists.";
  if (!server.sshReady) return `Suspend is not set up for ${server.name} (Settings › Servers).`;
  return null;
}

/** Whole seconds until `atMs`, rounded up, never below 0. */
export function secondsLeft(atMs: number, nowMs: number): number {
  return Math.max(0, Math.ceil((atMs - nowMs) / 1000));
}

/** What the system offers of `action` (D134 addendum 2); null for "nothing" or before it answered. */
export function offerOf(offers: PowerOffers | null, action: AfterJobs): Offer | null {
  return action === "nothing" || offers === null ? null : offers[action];
}

/**
 * What to tell about an offer: `blocked` when the system does not offer it (the choice is greyed
 * out), else a warning that it may still fail; null when it is offered.
 */
export function offerNote(offer: Offer | null): { blocked: boolean; text: string } | null {
  if (offer === null) return null;
  switch (offer.state) {
    case "available":
      return null;
    case "askFirst":
      return { blocked: false, text: "The system asks for a password first, which nobody answers once you have left." };
    case "unavailable":
      return { blocked: true, text: offer.reason };
    case "unknown":
      return { blocked: false, text: `Muxo could not ask the system: ${offer.reason}` };
  }
}
