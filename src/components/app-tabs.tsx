import type { KeyboardEvent } from "react";
import { cn } from "@/lib/utils";

export type AppTab = "main" | "subtitles" | "online" | "audio" | "settings" | "usage";

// In the order of the old app; "Usage" only in the development build (W2, D211).
export const TABS: { id: AppTab; label: string }[] = [
  { id: "main", label: "Main" },
  // Processing added subtitles in a batch (D74), as the old app's Subtitles tab.
  { id: "subtitles", label: "Subtitles" },
  // Searching and downloading subtitles on SubDL (D71).
  { id: "online", label: "Online subtitles" },
  // Lining up a second audio track with a reference and adding it (D141, D142).
  { id: "audio", label: "Audio sync" },
  { id: "settings", label: "Settings" },
  ...(import.meta.env.DEV ? [{ id: "usage" as const, label: "Usage" }] : []),
];

/** The id of the area a tab shows, for `aria-controls` / `aria-labelledby`. */
export const APP_PANEL_ID = "app-panel";

export function tabId(tab: AppTab): string {
  return `app-tab-${tab}`;
}

/**
 * The app's main tabs (style guide "Haupt-Tabs", as in the old app): Main with the file list and
 * the track table, Subtitles with the added subtitles (D74), Online subtitles from SubDL (D71),
 * Audio sync (D142), Settings full width. ← / → move between tabs, the active one is the only tab stop.
 * `settingsChanged` marks unsaved rules on the Settings tab.
 */
export function AppTabs({
  current,
  settingsChanged,
  onChange,
}: {
  current: AppTab;
  settingsChanged: boolean;
  onChange: (tab: AppTab) => void;
}) {
  function keyDown(event: KeyboardEvent<HTMLDivElement>) {
    const index = TABS.findIndex((tab) => tab.id === current);
    const step = event.key === "ArrowRight" ? 1 : event.key === "ArrowLeft" ? -1 : 0;
    if (step === 0) return;
    event.preventDefault();
    const next = TABS[(index + step + TABS.length) % TABS.length].id;
    onChange(next);
    document.getElementById(tabId(next))?.focus();
  }

  return (
    <div role="tablist" aria-label="Muxo" className="flex items-center self-stretch" onKeyDown={keyDown}>
      {TABS.map((tab) => {
        const selected = tab.id === current;
        return (
          <button
            key={tab.id}
            type="button"
            role="tab"
            id={tabId(tab.id)}
            aria-selected={selected}
            aria-controls={APP_PANEL_ID}
            tabIndex={selected ? 0 : -1}
            onClick={() => onChange(tab.id)}
            className={cn(
              "flex items-center gap-1.5 self-stretch border-b-2 px-4 text-sm font-medium transition-colors outline-hidden focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring",
              selected
                ? "border-primary text-primary"
                : "border-transparent text-muted-foreground hover:text-foreground",
            )}
          >
            {tab.label}
            {tab.id === "settings" && settingsChanged && (
              <span className="h-1.5 w-1.5 rounded-full bg-primary" title="Unsaved changes to the rules">
                <span className="sr-only">(unsaved changes)</span>
              </span>
            )}
          </button>
        );
      })}
    </div>
  );
}
