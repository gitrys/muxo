import { useEffect, useState, type ReactNode } from "react";
import { AudioWaveform, ChevronDown, CircleAlert, Eraser, SlidersHorizontal } from "lucide-react";
import {
  commands,
  type HiRuleCount,
  type HiRules_Serialize,
  type SubtitleTools_Serialize,
  type SubtitleToolsTab,
} from "@/bindings";
import { HiRulesSections } from "@/components/settings/subtitle-files-settings";
import { SyncSettings, type SyncSettingsState } from "@/components/settings/sync-settings";
import { useBackendValue } from "@/hooks/use-backend-value";
import type { useSubtitleFiles } from "@/hooks/use-subtitle-files";
import { messageOf, unwrap } from "@/lib/backend";
import { cn } from "@/lib/utils";

type SubtitleFiles = ReturnType<typeof useSubtitleFiles>;

const PANEL_ID = "subtitle-tools-panel";

const CLOSED: SubtitleTools_Serialize = { open: false, tab: "hi", manualMode: "shift" };

const TABS: { value: SubtitleToolsTab; label: string }[] = [
  { value: "hi", label: "Remove HI" },
  { value: "sync", label: "Sync" },
  // Moving the cues of the current row by hand (D104); no value of its own.
  { value: "manual", label: "Manual sync" },
];

const ICONS = { hi: Eraser, sync: AudioWaveform, manual: SlidersHorizontal } as const;

/**
 * The tools panel of the Subtitles tab (D93): open or not and its tab, kept by the backend for
 * the next start. Closed on "Remove HI" until opened.
 */
export function useSubtitleTools() {
  const state = useBackendValue(commands.subtitleTools, "The tools panel's state");
  return {
    tools: state.value ?? CLOSED,
    error: state.error,
    set: (next: SubtitleTools_Serialize) => void state.save(() => commands.setSubtitleTools(next)),
  };
}

/** How many of the main HI rules `rules` has on, counted by the backend; read again on a change. */
export function useHiRuleCount(rules: HiRules_Serialize | null) {
  const [count, setCount] = useState<HiRuleCount | null>(null);
  const [error, setError] = useState<string | null>(null);
  const key = rules === null ? null : JSON.stringify(rules);
  useEffect(() => {
    if (key === null) return;
    let active = true;
    void unwrap(() => commands.hiRuleCount(JSON.parse(key) as HiRules_Serialize), "Counting the HI rules failed")
      .then((data) => {
        if (!active) return;
        setCount(data);
        setError(null);
      })
      .catch((e: unknown) => {
        if (active) setError(messageOf(e));
      });
    return () => {
      active = false;
    };
  }, [key]);
  return { count, error };
}

/**
 * Three chips for the toolbar (D93, as the old app; D104): the HI rules and the sync engine at a
 * glance, and "Manual sync". A click opens the panel on that tool; a click on the tool already
 * open closes it. The sync chip keeps one width whatever the engine is called (D104), its name
 * shortened and whole in the tooltip.
 */
export function SubtitleToolsChips({
  tools,
  onChange,
  hiCount,
  engineName,
}: {
  tools: SubtitleTools_Serialize;
  onChange: (next: SubtitleTools_Serialize) => void;
  hiCount: HiRuleCount | null;
  /** The engine syncs take, with "(not installed)" if so; null while reading. */
  engineName: string | null;
}) {
  const values: Record<SubtitleToolsTab, string> = {
    hi: hiCount === null ? "…" : `${hiCount.active} of ${hiCount.total} rules`,
    sync: engineName ?? "…",
    manual: "",
  };
  return (
    <>
      {TABS.map((tab) => {
        const open = tools.open && tools.tab === tab.value;
        const Icon = ICONS[tab.value];
        const value = values[tab.value];
        return (
          <button
            key={tab.value}
            type="button"
            aria-expanded={open}
            aria-controls={PANEL_ID}
            aria-label={value === "" ? tab.label : `${tab.label} settings: ${value}`}
            // The panel has no head of its own (D93 addendum): what it would say is here.
            title={
              tab.value === "manual"
                ? `${open ? "Close" : "Show"} Manual sync: move the lines of the current row by hand, checked in mpv.`
                : `${tab.value === "sync" ? `Engine: ${value}. ` : ""}${open ? "Close" : "Show"} the ${tab.label} settings. Saved right away, the same as in Settings › Subtitle files; a Process already started keeps the settings it started with.`
            }
            onClick={() => onChange(open ? { ...tools, open: false } : { ...tools, open: true, tab: tab.value })}
            className={cn(
              "inline-flex h-8 items-center gap-1.5 rounded-md border px-2.5 text-xs transition-colors",
              "focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring",
              open ? "border-primary/50 bg-accent" : "border-border bg-background hover:bg-accent",
              // One width whatever the engine is called (D104).
              tab.value === "sync" && "w-52",
            )}
          >
            <Icon className="h-3.5 w-3.5 shrink-0" aria-hidden />
            <span className="shrink-0">{tab.label}</span>
            {value !== "" && <span className="min-w-0 flex-1 truncate text-left font-semibold">{value}</span>}
            <ChevronDown
              className={cn("h-3 w-3 shrink-0 text-muted-foreground motion-safe:transition-transform", open && "rotate-180")}
              aria-hidden
            />
          </button>
        );
      })}
    </>
  );
}

/**
 * The panel below the toolbar (D93): the HI rules or the sync settings, the same building blocks
 * and values as Settings › Subtitle files, saved on each change. Always 45 % of the window high,
 * so the table stays in sight and in place; it scrolls itself. Nothing while closed. No head of its own: the
 * chips open, switch and close it (D93 addendum).
 */
export function SubtitleToolsPanel({
  tools,
  files,
  sync,
  manual,
}: {
  tools: SubtitleTools_Serialize;
  files: SubtitleFiles;
  sync: SyncSettingsState;
  /** "Manual sync" for the current row (D104). */
  manual: ReactNode;
}) {
  if (!tools.open) return null;
  const label = TABS.find((tab) => tab.value === tools.tab)?.label ?? "Tool";
  return (
    <section id={PANEL_ID} aria-label={`${label} settings`} className="flex shrink-0 flex-col border-b bg-background">
      {/* `relative`: the `sr-only` text of a changed-value dot is clipped in here, not by the tab
          around it (observation after D68/D69 addenda). */}
      {/* Always 45 % of the window high, with the scrollbar's room kept: switching tool or engine
          neither moves the table below nor narrows the columns (D93 addendum). */}
      <div className="relative h-[45vh] min-w-0 overflow-y-auto p-4 [scrollbar-gutter:stable]">
        {tools.tab === "manual" ? (
          manual
        ) : tools.tab === "hi" ? (
          files.rules === null ? (
            <p
              role={files.error ? "alert" : undefined}
              className={cn("flex items-center gap-1.5 text-xs", files.error ? "text-destructive" : "text-muted-foreground")}
            >
              {files.error && <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />}
              {files.error ?? "Reading…"}
            </p>
          ) : (
            <div className="grid gap-4 [grid-template-columns:repeat(auto-fill,minmax(24rem,1fr))]">
              <HiRulesSections files={files} />
            </div>
          )
        ) : (
          // "Sync" and the engine's options side by side while there is room (D93 addendum).
          <div className="grid items-start gap-4 [grid-template-columns:repeat(auto-fill,minmax(30rem,1fr))]">
            <SyncSettings sync={sync} />
          </div>
        )}
      </div>
    </section>
  );
}
