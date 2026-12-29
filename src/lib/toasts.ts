/**
 * Short messages in a corner of the window (Inventar 11.6, D33): what an action started or did,
 * e.g. "Added 3 files." An info disappears by itself after a while; a warning stays until it is
 * closed and can be copied. Errors are not toasts: they stay where they happen (D33).
 *
 * A notice (D38) is a toast for a state, e.g. "Missing tools": it stays until it is closed or its
 * reason is gone, and newer toasts never push it out.
 */

import type { ShortMessage } from "@/lib/short-list";

export type ToastTone = "info" | "warning";

/** A button on a toast, e.g. "Open folder" (ta_01); it closes the toast when used. */
export type ToastAction = { label: string; run: () => void };

/** `full`: what "Copy" copies when `text` cuts a list short (D223). */
export type Toast = { id: number; text: string; full?: string; tone: ToastTone; action?: ToastAction; sticky?: boolean };

/** How long an info stays. */
export const INFO_MS = 6000;
/** How long an info with a button stays: time to read it and reach the button (WCAG 2.2.1, ta02 F5). */
export const INFO_ACTION_MS = 10000;
/** More at once push the oldest out; notices are never pushed out. */
export const MAX_TOASTS = 4;

let toasts: Toast[] = [];
let nextId = 1;
const listeners = new Set<() => void>();
const timers = new Map<number, ReturnType<typeof setTimeout>>();
/** What holds a toast open while the user is at it: the mouse over it, the focus in it (ta02 F5). */
export type ToastHold = "pointer" | "focus";
const holds = new Map<number, Set<ToastHold>>();

function emit() {
  for (const listener of listeners) listener();
}

export function showToast(message: string | ShortMessage, tone: ToastTone = "info", action?: ToastAction): number {
  const said = typeof message === "string" ? { text: message } : message;
  return add({ ...said, tone, ...(action === undefined ? {} : { action }) });
}

/** Shows a notice: no time limit, and newer toasts do not push it out (D38). */
export function showNotice(text: string, tone: ToastTone = "info", action?: ToastAction): number {
  return add({ text, tone, sticky: true, ...(action === undefined ? {} : { action }) });
}

function add(toast: Omit<Toast, "id">): number {
  const id = nextId++;
  let kept = [...toasts, { id, ...toast }];
  // Too many: the oldest ordinary toasts go first; notices stay.
  while (kept.length > MAX_TOASTS) {
    const oldest = kept.find((t) => !t.sticky);
    if (oldest === undefined) break;
    clearTimer(oldest.id);
    kept = kept.filter((t) => t !== oldest);
  }
  toasts = kept;
  startTimer({ id, ...toast });
  emit();
  return id;
}

/** Infos go by themselves; warnings and notices stay until they are closed. */
function startTimer(toast: Toast) {
  if (toast.tone !== "info" || toast.sticky) return;
  const ms = toast.action === undefined ? INFO_MS : INFO_ACTION_MS;
  timers.set(toast.id, setTimeout(() => dismissToast(toast.id), ms));
}

/** Stops the clock of a toast while the mouse is over it or the focus is in it. */
export function holdToast(id: number, by: ToastHold): void {
  const toast = toasts.find((t) => t.id === id);
  if (toast === undefined) return;
  const held = holds.get(id) ?? new Set<ToastHold>();
  held.add(by);
  holds.set(id, held);
  clearTimer(id);
}

/** Lets the clock run again, from the start, once nothing holds the toast any more. */
export function releaseToast(id: number, by: ToastHold): void {
  const held = holds.get(id);
  if (held === undefined) return;
  held.delete(by);
  if (held.size > 0) return;
  holds.delete(id);
  const toast = toasts.find((t) => t.id === id);
  if (toast !== undefined && !timers.has(id)) startTimer(toast);
}

export function dismissToast(id: number): void {
  clearTimer(id);
  holds.delete(id);
  const before = toasts.length;
  toasts = toasts.filter((toast) => toast.id !== id);
  if (toasts.length !== before) emit();
}

function clearTimer(id: number) {
  const timer = timers.get(id);
  if (timer !== undefined) clearTimeout(timer);
  timers.delete(id);
}

/** For `useSyncExternalStore`. */
export function subscribeToasts(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

export function currentToasts(): Toast[] {
  return toasts;
}

/** A notice for a state; `key` tells one occurrence from the next (e.g. a job id). */
export type Notice = { key: string; text: string; tone: ToastTone; action?: ToastAction };

/**
 * One place for a notice (D38): `update` shows it while one is given and closes it when `null`
 * comes (the reason is gone) or another key. One the user closed stays closed until its key
 * changes, so a notice never comes back by itself while nothing new happened. Its button does what
 * the notice given last says, so it counts from where the window is then, not from where it was
 * when the notice appeared.
 */
export function createNoticeSlot() {
  let shown: { key: string; id: number } | null = null;
  let latest: Notice | null = null;
  const close = () => {
    if (shown !== null) dismissToast(shown.id);
    shown = null;
  };
  return {
    update(notice: Notice | null) {
      latest = notice;
      if (notice === null) return close();
      if (shown?.key === notice.key) return;
      close();
      const { action } = notice;
      const current = action && { label: action.label, run: () => latest?.action?.run() };
      shown = { key: notice.key, id: showNotice(notice.text, notice.tone, current) };
    },
    close,
  };
}
