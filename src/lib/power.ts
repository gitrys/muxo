import type { AfterJobs, Offer, PowerOffers } from "@/bindings";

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

/** The countdown's title, e.g. "Shutting down in 42 s". */
export function countdownTitle(action: AfterJobs, seconds: number): string {
  const doing =
    action === "shutDown" ? "Shutting down" : action === "hibernate" ? "Hibernating" : "Going to sleep";
  return `${doing} in ${seconds} s`;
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
