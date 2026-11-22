/**
 * Short messages in a corner of the window (Inventar 11.6, D33): what an action started or did,
 * e.g. "Added 3 files." An info disappears by itself after a while; a warning stays until it is
 * closed and can be copied. Errors are not toasts: they stay where they happen (D33).
 */

export type ToastTone = "info" | "warning";

/** A button on a toast, e.g. "Open folder" (ta_01); it closes the toast when used. */
export type ToastAction = { label: string; run: () => void };

export type Toast = { id: number; text: string; tone: ToastTone; action?: ToastAction };

/** How long an info stays. */
export const INFO_MS = 6000;
/** More at once push the oldest out. */
export const MAX_TOASTS = 4;

let toasts: Toast[] = [];
let nextId = 1;
const listeners = new Set<() => void>();
const timers = new Map<number, ReturnType<typeof setTimeout>>();

function emit() {
  for (const listener of listeners) listener();
}

export function showToast(text: string, tone: ToastTone = "info", action?: ToastAction): number {
  const id = nextId++;
  const kept = [...toasts, action === undefined ? { id, text, tone } : { id, text, tone, action }];
  for (const dropped of kept.slice(0, Math.max(0, kept.length - MAX_TOASTS))) clearTimer(dropped.id);
  toasts = kept.slice(-MAX_TOASTS);
  if (tone === "info") timers.set(id, setTimeout(() => dismissToast(id), INFO_MS));
  emit();
  return id;
}

export function dismissToast(id: number): void {
  clearTimer(id);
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
