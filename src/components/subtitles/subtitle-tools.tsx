import { useEffect, useState } from "react";
import { AudioWaveform, ChevronDown, CircleAlert, Eraser, X } from "lucide-react";
import {
  commands,
  type HiRuleCount,
  type HiRules_Serialize,
  type SubtitleTools_Serialize,
  type SubtitleToolsTab,
} from "@/bindings";
import { Button } from "@/components/ui/button";
import { HiRulesSections } from "@/components/settings/subtitle-files-settings";
import { SegmentedControl } from "@/components/settings/settings-form";
import { SyncSettings, type SyncSettingsState } from "@/components/settings/sync-settings";
import { useBackendValue } from "@/hooks/use-backend-value";
import type { useSubtitleFiles } from "@/hooks/use-subtitle-files";
import { messageOf, unwrap } from "@/lib/backend";
import { cn } from "@/lib/utils";

type SubtitleFiles = ReturnType<typeof useSubtitleFiles>;

const PANEL_ID = "subtitle-tools-panel";

const CLOSED: SubtitleTools_Serialize = { open: false, tab: "hi" };

const TABS: { value: SubtitleToolsTab; label: string }[] = [
  { value: "hi", label: "Remove HI" },
  { value: "sync", label: "Sync" },
];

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
 * Two chips for the toolbar (D93, as the old app): the HI rules and the sync engine at a glance.
 * A click opens the panel on that tool; a click on the tool already open closes it.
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
  };
  return (
    <>
      {TABS.map((tab) => {
        const open = tools.open && tools.tab === tab.value;
        const Icon = tab.value === "hi" ? Eraser : AudioWaveform;
        return (
          <button
            key={tab.value}
            type="button"
            aria-expanded={open}
            aria-controls={PANEL_ID}
            aria-label={`${tab.label} settings: ${values[tab.value]}`}
            title={open ? `Close the ${tab.label} settings` : `Show the ${tab.label} settings`}
            onClick={() => onChange(open ? { ...tools, open: false } : { open: true, tab: tab.value })}
            className={cn(
              "inline-flex h-8 items-center gap-1.5 rounded-md border px-2.5 text-xs transition-colors",
              "focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring",
              open ? "border-primary/50 bg-accent" : "border-border bg-background hover:bg-accent",
            )}
          >
            <Icon className="h-3.5 w-3.5" aria-hidden />
            <span>{tab.label}</span>
            <span className="font-semibold">{values[tab.value]}</span>
            <ChevronDown
              className={cn("h-3 w-3 text-muted-foreground motion-safe:transition-transform", open && "rotate-180")}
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
 * and values as Settings › Subtitle files, saved on each change. At most 45 % of the window high,
 * so the table stays in sight; it scrolls itself. Nothing while closed.
 */
export function SubtitleToolsPanel({
  tools,
  onChange,
  files,
  sync,
}: {
  tools: SubtitleTools_Serialize;
  onChange: (next: SubtitleTools_Serialize) => void;
  files: SubtitleFiles;
  sync: SyncSettingsState;
}) {
  if (!tools.open) return null;
  return (
    <section id={PANEL_ID} aria-label="Subtitle tool settings" className="flex shrink-0 flex-col border-b bg-background">
      <div className="flex flex-wrap items-center gap-3 border-b px-4 py-1.5">
        <SegmentedControl
          label="Subtitle tool"
          value={tools.tab}
          options={TABS}
          onChange={(tab) => onChange({ ...tools, tab })}
        />
        <span className="ml-auto text-xs text-muted-foreground">
          Saved right away; the same settings as in Settings › Subtitle files.
        </span>
        <Button
          size="icon-sm"
          variant="ghost"
          aria-label="Close the tool settings"
          title="Close"
          onClick={() => onChange({ ...tools, open: false })}
        >
          <X aria-hidden />
        </Button>
      </div>
      {/* `relative`: the `sr-only` text of a changed-value dot is clipped in here, not by the tab
          around it (observation after D68/D69 addenda). */}
      <div className="relative max-h-[45vh] min-w-0 overflow-y-auto p-4">
        {tools.tab === "hi" ? (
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
          <div className="max-w-[52rem]">
            <SyncSettings sync={sync} />
          </div>
        )}
      </div>
    </section>
  );
}
