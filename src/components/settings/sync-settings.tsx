import { useEffect, useRef, useState } from "react";
import { CircleAlert, Wrench } from "lucide-react";
import {
  type AudioKeeping_Serialize,
  commands,
  type EngineInfo_Serialize,
  type EngineOption_Serialize,
  type KeepAudio,
  type OptionValue,
  type SyncSettings_Serialize,
  type ToolPackage,
} from "@/bindings";
import { Button } from "@/components/ui/button";
import { useBackendValue } from "@/hooks/use-backend-value";
import { useJobs } from "@/hooks/use-jobs";
import { describeSilero, engineChoices, engineLabel, latestSileroJob, moreEnginesLabel } from "@/lib/subtitle-sync";
import { cn } from "@/lib/utils";
import { FIELD, SegmentedControl, SettingRow, SettingsSection, Switch } from "./settings-form";

/**
 * The link to the engines a choice leaves out (D111), to the first one's package in the Tools
 * view; nothing when every engine is listed.
 */
export function MoreEnginesLink({
  more,
  onShowTool,
  className,
}: {
  more: EngineInfo_Serialize[];
  onShowTool: (tool: ToolPackage) => void;
  className?: string;
}) {
  const first = more[0];
  if (first === undefined) return null;
  return (
    <Button
      size="sm"
      variant="link"
      className={cn("h-auto self-start px-0 text-xs", className)}
      onClick={() => onShowTool(first.package)}
    >
      <Wrench aria-hidden />
      {moreEnginesLabel(more.length)}
    </Button>
  );
}

/** An option's default, from its description. */
function defaultOf(option: EngineOption_Serialize): OptionValue {
  return option.default;
}

/**
 * The sync settings and the engines as the backend keeps them (D68), read again after silero
 * changed (its choices come or go, D70). Used by Settings › Subtitle files and by the Subtitles
 * tab, whose syncs take the engine chosen here (D93).
 */
export function useSyncSettings() {
  const settings = useBackendValue(commands.syncSettings, "The sync settings");
  const engineList = useBackendValue(commands.syncEngines, "The sync engines");
  const sileroChanged = () => {
    void engineList.update(() => commands.syncEngines(), (data) => data, "The sync engines could not be read");
    void settings.save(() => commands.syncSettings());
  };
  // Here, not in the silero row: that row is shown only with ffsubsync, and a setup that ends
  // while another engine is chosen must still bring silero's choices.
  useSileroSetupEnd(sileroChanged);
  return { settings, engineList, sileroChanged };
}

export type SyncSettingsState = ReturnType<typeof useSyncSettings>;

/**
 * Settings › Subtitle files › Sync (D68), and the Sync tab of the Subtitles tab's tools panel
 * (D93): first what holds for every engine (the engine syncs start with, with a sentence on it,
 * and the check), then under their own heading the options of the chosen engine only (the
 * others' stay saved), with silero's switch for an engine that can use it. Options are made from
 * the engines' descriptions, so a new engine brings its own. The engine is chosen from a list of
 * the installed ones, with a link to the others in Tools (D111). `id`: the anchor a link opens it
 * at; `onShowTool`: shows a package in the Tools view.
 */
export function SyncSettings({
  sync,
  id,
  onShowTool,
}: {
  sync: SyncSettingsState;
  id?: string;
  onShowTool: (tool: ToolPackage) => void;
}) {
  const { settings, engineList, sileroChanged } = sync;
  const engines = engineList.value;
  // A failed read is said, not left as "Reading…" (audit rules 2–15, point 5).
  const error = settings.error ?? engineList.error;

  if (settings.value === null || engines === null) {
    return (
      <SettingsSection title="Sync">
        <p role={error ? "alert" : undefined} className={cn("py-3 text-xs", error ? "text-destructive" : "text-muted-foreground")}>
          {error ?? "Reading…"}
        </p>
      </SettingsSection>
    );
  }
  const current = settings.value;
  const save = (next: SyncSettings_Serialize) => void settings.save(() => commands.setSyncSettings(next));
  const setValue = (engine: string, key: string, value: OptionValue) =>
    save({ ...current, options: { ...current.options, [engine]: { ...current.options[engine], [key]: value } } });
  // Only the chosen engine's options are shown; the others' stay saved (observation 13).
  const chosen = engines.find((e) => e.id === current.engine) ?? engines[0];

  const hasOptions = chosen !== undefined && (chosen.options.length > 0 || chosen.usesSilero);
  // The backend lists the default engine first.
  const { listed, more } = engineChoices(engines, chosen?.id ?? null);

  // Two sections, so the tools panel can set them side by side (D93 addendum): what holds for
  // every engine, and the chosen engine's own options. The settings page stacks them.
  return (
    <>
      {/* The anchor only once read, so a link waits for the full section (D80). */}
      <SettingsSection id={id} title="Sync">
        <SettingRow
          name="Engine"
          hint={
            <>
              The one “Sync to audio…” starts with; each sync can take another.
              {/* Room for two lines, so the row keeps its height whichever engine is chosen. */}
              {chosen && <span className="mt-1 block min-h-8 text-foreground">{chosen.summary}</span>}
              {chosen?.missing && (
                <span className="mt-1 flex items-center gap-1.5 text-warning">
                  <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
                  {chosen.missing}
                </span>
              )}
            </>
          }
          disabled={settings.busy}
          // No "Reset" or changed-value dot here: the engine that is the default says so in its
          // label (D93 addendum). The backend lists it first.
        >
          {/* A list, not segments: it stays one field wide however many engines come (D111). */}
          <span className="flex flex-col items-end gap-1">
            <select
              aria-label="Engine"
              className={cn(FIELD, "w-48")}
              disabled={settings.busy}
              value={chosen?.id ?? ""}
              onChange={(event) => save({ ...current, engine: event.target.value })}
            >
              {listed.map((e) => (
                <option key={e.id} value={e.id}>
                  {engineLabel(e, e.id === engines[0]?.id)}
                </option>
              ))}
            </select>
            <MoreEnginesLink more={more} onShowTool={onShowTool} />
          </span>
        </SettingRow>
        <SettingRow
          name="Reject implausible sync"
          hint="For every engine. Keeps the subtitle as it was when the cues moved by very different amounts. A sync that splits on purpose (e.g. a missing ad break) is refused too; turn this off for such files."
          disabled={settings.busy}
          onReset={current.rejectImplausible ? () => save({ ...current, rejectImplausible: false }) : null}
        >
          <Switch
            checked={current.rejectImplausible}
            label="Reject implausible sync"
            disabled={settings.busy}
            onChange={(on) => save({ ...current, rejectImplausible: on })}
          />
        </SettingRow>
        {error && (
          <p role="alert" className="flex items-center gap-1.5 py-2 text-xs text-destructive">
            <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
            {error}
          </p>
        )}
      </SettingsSection>
      {hasOptions && (
        <SettingsSection title={`Options for ${chosen.name}`}>
          {chosen.options.map((option) => {
            const value = current.options[chosen.id]?.[option.key] ?? defaultOf(option);
            const fallback = defaultOf(option);
            return (
              <SettingRow
                key={`${chosen.id}-${option.key}`}
                name={option.label}
                hint={option.hint ?? undefined}
                disabled={settings.busy}
                onReset={value === fallback ? null : () => setValue(chosen.id, option.key, fallback)}
              >
                <OptionField
                  option={option}
                  value={value}
                  // The engine stays in the accessible name: the visible one is in the section title.
                  label={`${chosen.name}: ${option.label}`}
                  disabled={settings.busy}
                  onChange={(next) => setValue(chosen.id, option.key, next)}
                />
              </SettingRow>
            );
          })}
          {/* Only with an engine that can use silero (ffsubsync): it belongs to its options. */}
          {chosen.usesSilero && <SileroRow onChanged={sileroChanged} />}
        </SettingsSection>
      )}
    </>
  );
}

/** The lines Visual sync starts on when nothing else is set (backend: `VisualLines::default`). */
const VISUAL_LINES_DEFAULT = 5;
/** Largest line number (backend: `VISUAL_LINE_MAX`). */
const VISUAL_LINE_MAX = 99;

/**
 * "Visual sync" on the settings page (D105 addendum): the lines its two scenes start on, the
 * `n`-th from the start and from the end. Saved with the sync settings; only on this page, not in
 * the tools panel of the Subtitles tab.
 */
export function VisualSyncSettings({ sync }: { sync: SyncSettingsState }) {
  const { settings } = sync;
  if (settings.value === null) return null;
  const current = settings.value;
  const lines = current.visualLines;
  const save = (next: SyncSettings_Serialize) => void settings.save(() => commands.setSyncSettings(next));
  const rows = [
    {
      key: "fromStart",
      name: "Scene A starts at line",
      hint: "Counted from the start. The very first lines are often notes like “Subtitles by …” that nobody speaks.",
      value: lines.fromStart,
    },
    {
      key: "fromEnd",
      name: "Scene B starts at line, from the end",
      hint: "Counted from the end. A subtitle with too few lines starts on its first and last line.",
      value: lines.fromEnd,
    },
  ] as const;
  return (
    <SettingsSection title="Visual sync">
      {rows.map((row) => (
        <SettingRow
          key={row.key}
          name={row.name}
          hint={row.hint}
          disabled={settings.busy}
          onReset={
            row.value === VISUAL_LINES_DEFAULT
              ? null
              : () => save({ ...current, visualLines: { ...lines, [row.key]: VISUAL_LINES_DEFAULT } })
          }
        >
          <DecimalField
            key={String(row.value)}
            value={row.value}
            min={1}
            max={VISUAL_LINE_MAX}
            label={row.name}
            disabled={settings.busy}
            onCommit={(n) => save({ ...current, visualLines: { ...lines, [row.key]: Math.round(n) } })}
          />
        </SettingRow>
      ))}
    </SettingsSection>
  );
}

/** How long cut-out audio is kept by default (backend: `AudioKeeping::default`). */
const KEEP_AUDIO_DEFAULT: AudioKeeping_Serialize = { until: "untilDone", limitGb: 5 };
/** The range of the limit (backend: `AUDIO_LIMIT_MIN_GB`, `AUDIO_LIMIT_MAX_GB`). */
const AUDIO_LIMIT_MIN_GB = 1;
const AUDIO_LIMIT_MAX_GB = 500;

const KEEP_AUDIO_CHOICES: { value: KeepAudio; label: string }[] = [
  { value: "untilDone", label: "Until the file is done" },
  { value: "untilClosed", label: "Until Muxo closes" },
];

/**
 * "Cut-out audio" on the settings page (D122): how long the audio a sync cut out of a file is kept,
 * so another try (another subtitle, engine or option) does not cut it out again, and how much of
 * it at most. Saved with the sync settings; only on this page.
 */
export function KeepAudioSettings({ sync }: { sync: SyncSettingsState }) {
  const { settings } = sync;
  if (settings.value === null) return null;
  const current = settings.value;
  const keep = current.keepAudio;
  const save = (next: AudioKeeping_Serialize) =>
    void settings.save(() => commands.setSyncSettings({ ...current, keepAudio: next }));
  const untilDone = keep.until === "untilDone";
  return (
    <SettingsSection title="Cut-out audio">
      <SettingRow
        name="Keep cut-out audio"
        hint={
          untilDone
            ? "Also across restarts, until the file is remuxed or edited in place, or removed from the list. About 115 MB per hour of film."
            : "The last three used, until Muxo starts again."
        }
        disabled={settings.busy}
        onReset={keep.until === KEEP_AUDIO_DEFAULT.until ? null : () => save({ ...keep, until: KEEP_AUDIO_DEFAULT.until })}
      >
        <SegmentedControl
          label="Keep cut-out audio"
          value={keep.until}
          options={KEEP_AUDIO_CHOICES}
          disabled={settings.busy}
          onChange={(until) => save({ ...keep, until })}
        />
      </SettingRow>
      <SettingRow
        name="Largest size (GB)"
        hint={
          untilDone
            ? "When the kept audio grows beyond this, the least recently used goes first."
            : "Only with “Until the file is done”."
        }
        disabled={settings.busy || !untilDone}
        onReset={
          keep.limitGb === KEEP_AUDIO_DEFAULT.limitGb ? null : () => save({ ...keep, limitGb: KEEP_AUDIO_DEFAULT.limitGb })
        }
      >
        <DecimalField
          key={String(keep.limitGb)}
          value={keep.limitGb}
          min={AUDIO_LIMIT_MIN_GB}
          max={AUDIO_LIMIT_MAX_GB}
          label="Largest size of kept audio in GB"
          disabled={settings.busy || !untilDone}
          onCommit={(n) => save({ ...keep, limitGb: Math.round(n) })}
        />
      </SettingRow>
    </SettingsSection>
  );
}

/**
 * The latest silero setup job and whether it waits or runs; `onEnd` is called once each time a
 * run ends. Only the end counts, so `onEnd` is taken from a ref instead of starting the effect anew.
 */
function useSileroSetupEnd(onEnd: () => void) {
  const { jobs } = useJobs();
  const job = latestSileroJob(jobs);
  const running = job !== undefined && (job.state === "queued" || job.state === "running");
  const callback = useRef(onEnd);
  useEffect(() => {
    callback.current = onEnd;
  });
  const wasRunning = useRef(false);
  useEffect(() => {
    if (wasRunning.current && !running) callback.current();
    wasRunning.current = running;
  }, [running]);
  return { job, running };
}

/**
 * silero for ffsubsync (D70): on sets it up as a job (PyTorch for the CPU and silero into Muxo's
 * Python, shown here and in the bottom bar); off keeps the files. Without Muxo's Python it cannot
 * be switched on and says why.
 */
function SileroRow({ onChanged }: { onChanged: () => void }) {
  const status = useBackendValue(commands.sileroStatus, "The silero state");
  // When a setup ends, the row reads its state again (the section reads the engines).
  const { job, running } = useSileroSetupEnd(() => void status.save(() => commands.sileroStatus()));

  const value = status.value;
  const set = (on: boolean) =>
    void status.save(() => commands.setSilero(on)).then((saved) => {
      if (saved) onChanged();
    });
  const line = value === null ? null : describeSilero(value, job);
  const name = "silero for ffsubsync";
  return (
    <SettingRow
      name={name}
      hint={
        <>
          More accurate speech detection for ffsubsync. Switching it on downloads PyTorch for the CPU
          and silero into Muxo's Python (about 0.7 GB more on Windows, 0.9 GB on Linux). Switching it off does not
          remove them: the space stays used, and switching on again needs no download.
          {line?.text && (
            <span
              role={line.warning ? "alert" : "status"}
              className={cn("mt-1 flex items-center gap-1.5", line.warning && "text-destructive")}
            >
              {line.warning && <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />}
              <span className="select-text">{line.text}</span>
            </span>
          )}
          {status.error && (
            <span role="alert" className="mt-1 flex items-center gap-1.5 text-destructive">
              <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
              <span className="select-text">{status.error}</span>
            </span>
          )}
        </>
      }
      disabled={status.busy}
    >
      <span className="flex items-center gap-2">
        {line?.retry && (
          <Button size="sm" variant="outline" disabled={status.busy || running} onClick={() => set(true)}>
            Set up
          </Button>
        )}
        <Switch
          checked={value?.enabled ?? false}
          label={name}
          disabled={value === null || status.busy || (!value.enabled && value.unavailable !== null)}
          onChange={set}
        />
      </span>
    </SettingRow>
  );
}

/** Up to this many choices show as segments; more as a list. */
const SEGMENTS_MAX = 3;

/** The control for one option, by its type. */
function OptionField({
  option,
  value,
  label,
  disabled,
  onChange,
}: {
  option: EngineOption_Serialize;
  value: OptionValue;
  label: string;
  disabled: boolean;
  onChange: (value: OptionValue) => void;
}) {
  switch (option.kind) {
    case "toggle":
      return <Switch checked={value === true} label={label} disabled={disabled} onChange={onChange} />;
    case "choice":
      // More than a few choices (speech detection with silero: seven) would be too wide as segments.
      return option.choices.length > SEGMENTS_MAX ? (
        <select
          aria-label={label}
          className={cn(FIELD, "w-56")}
          disabled={disabled}
          value={typeof value === "string" ? value : option.default}
          onChange={(event) => onChange(event.target.value)}
        >
          {option.choices.map((choice) => (
            <option key={choice.value} value={choice.value}>
              {choice.label}
            </option>
          ))}
        </select>
      ) : (
        <SegmentedControl
          label={label}
          value={typeof value === "string" ? value : option.default}
          options={option.choices}
          disabled={disabled}
          onChange={onChange}
        />
      );
    case "number":
      return (
        <DecimalField
          key={String(value)}
          value={typeof value === "number" ? value : (option.default ?? 0)}
          min={option.min ?? 0}
          max={option.max ?? Number.MAX_SAFE_INTEGER}
          label={label}
          disabled={disabled}
          onCommit={onChange}
        />
      );
  }
}

/** A number with decimals, saved when left or on Enter; outside its range it goes back. */
export function DecimalField({
  value,
  min,
  max,
  label,
  disabled,
  onCommit,
}: {
  value: number;
  min: number;
  max: number;
  label: string;
  disabled: boolean;
  onCommit: (value: number) => void;
}) {
  const [draft, setDraft] = useState(String(value));
  const commit = () => {
    const number = Number(draft.replace(",", "."));
    if (draft.trim() !== "" && Number.isFinite(number) && number >= min && number <= max) {
      if (number !== value) onCommit(number);
    } else setDraft(String(value));
  };
  return (
    <input
      type="text"
      inputMode="decimal"
      aria-label={`${label} (${min}–${max})`}
      className={cn(FIELD, "w-20 text-right tabular-nums")}
      disabled={disabled}
      value={draft}
      onChange={(event) => setDraft(event.target.value)}
      onBlur={commit}
      onKeyDown={(event) => {
        if (event.key === "Enter") commit();
        if (event.key === "Escape") setDraft(String(value));
      }}
    />
  );
}
