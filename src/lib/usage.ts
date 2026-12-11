/**
 * Usage tracking for the development build only (W2, D211): which controls are used how often, on
 * which tab, by click or right-click, and how the user moves between tabs. Kept in the webview's
 * localStorage on this PC, never sent anywhere; a release build records nothing. It answers
 * questions of the audit (G23 "⋯" for files, G32 F11 the two Remux buttons, G35 F17 shortcuts).
 */

export type UsageWay = "click" | "right-click" | "key";

export type UsageEntry = { tab: string; label: string; way: UsageWay; count: number; last: number };

export type UsageStore = {
  version: 1;
  since: number;
  entries: Record<string, UsageEntry>;
  /** Moves between tabs, keyed "from→to". */
  flows: Record<string, number>;
};

export const USAGE_KEY = "muxo.usage.v1";

export function emptyUsage(now: number): UsageStore {
  return { version: 1, since: now, entries: {}, flows: {} };
}

/** What counts as a control the user used. */
const CONTROL =
  "button, a[href], select, summary, input[type='checkbox'], input[type='radio'], [role='menuitem'], [role='menuitemcheckbox'], [role='menuitemradio'], [role='tab'], [role='option'], [role='switch'], [role='checkbox'], [role='radio']";

/**
 * The name of a control, the same each time: its own `data-usage`, else its accessible name or
 * text. Names of files and numbers are replaced, so "Select Film.mkv" and "Select Show.mkv" count
 * as one ("Select …").
 */
export function controlLabel(target: Element | null): string | null {
  const control = target?.closest(CONTROL);
  if (!control) return null;
  const raw =
    control.getAttribute("data-usage") ??
    control.getAttribute("aria-label") ??
    (control.textContent?.trim() || control.getAttribute("title") || control.tagName.toLowerCase());
  return normalizeLabel(raw);
}

export function normalizeLabel(raw: string): string {
  return raw
    .replace(/\s+/g, " ")
    .replace(/\S+\.(mkv|mp4|avi|m4v|webm|srt|ass|ssa|sup|idx|sub|vtt|zip|rar|7z|mka|ac3|dts|flac|eac3)\b/gi, "…")
    .replace(/\d+([.,:]\d+)*/g, "#")
    .trim()
    .slice(0, 80);
}

export function recordUse(store: UsageStore, tab: string, label: string, way: UsageWay, now: number): UsageStore {
  const key = `${tab}\n${way}\n${label}`;
  const before = store.entries[key];
  return {
    ...store,
    entries: { ...store.entries, [key]: { tab, label, way, count: (before?.count ?? 0) + 1, last: now } },
  };
}

export function recordFlow(store: UsageStore, from: string, to: string): UsageStore {
  if (from === to) return store;
  const key = `${from}→${to}`;
  return { ...store, flows: { ...store.flows, [key]: (store.flows[key] ?? 0) + 1 } };
}

/** The stored value, or a new store when there is none or it cannot be read. */
export function parseUsage(text: string | null, now: number): UsageStore {
  if (text === null) return emptyUsage(now);
  try {
    const value = JSON.parse(text) as Partial<UsageStore>;
    if (value.version !== 1 || typeof value.entries !== "object" || typeof value.flows !== "object") return emptyUsage(now);
    return { version: 1, since: value.since ?? now, entries: value.entries ?? {}, flows: value.flows ?? {} };
  } catch {
    return emptyUsage(now);
  }
}

/** The entries most used first, with their share of the most used one (0–1) for the heat column. */
export function rankedUses(store: UsageStore, tab: string | null): (UsageEntry & { heat: number })[] {
  const list = Object.values(store.entries)
    .filter((e) => tab === null || e.tab === tab)
    .sort((a, b) => b.count - a.count || a.label.localeCompare(b.label));
  const top = list[0]?.count ?? 1;
  return list.map((e) => ({ ...e, heat: e.count / top }));
}

/** The tabs as rows and columns of the flow table: how often the user went from one to the other. */
export function flowMatrix(store: UsageStore, tabs: readonly string[]): number[][] {
  return tabs.map((from) => tabs.map((to) => store.flows[`${from}→${to}`] ?? 0));
}
