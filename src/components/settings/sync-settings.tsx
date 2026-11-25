import { useEffect, useRef, useState } from "react";
import { CircleAlert } from "lucide-react";
import {
  commands,
  type EngineInfo_Serialize,
  type EngineOption_Serialize,
  type OptionValue,
  type SyncSettings_Serialize,
} from "@/bindings";
import { Button } from "@/components/ui/button";
import { useBackendValue } from "@/hooks/use-backend-value";
import { useJobs } from "@/hooks/use-jobs";
import { describeSilero, latestSileroJob } from "@/lib/subtitle-sync";
import { SYNC_SETTINGS } from "@/lib/navigation";
import { cn } from "@/lib/utils";
import { FIELD, SegmentedControl, SettingRow, SettingsSection, Switch } from "./settings-form";

/** An option's default, from its description. */
function defaultOf(option: EngineOption_Serialize): OptionValue {
  return option.default;
}

/**
 * Settings › Subtitle files › Sync (D68): the engine "Sync to audio…" starts with, the check, and
 * every engine's options, made from the engines' descriptions, so a new engine brings its own.
 */
export function SyncSettings() {
  const settings = useBackendValue(commands.syncSettings, "The sync settings");
  const [engines, setEngines] = useState<EngineInfo_Serialize[] | null>(null);
  // Read the engines again after silero changed (its choice comes or goes, D70).
  const [enginesRead, setEnginesRead] = useState(0);
  useEffect(() => {
    let active = true;
    void commands
      .syncEngines()
      .then((result) => {
        if (active && result.status === "ok") setEngines(result.data);
      })
      .catch(() => {});
    return () => {
      active = false;
    };
  }, [enginesRead]);
  const sileroChanged = () => {
    setEnginesRead((n) => n + 1);
    void settings.save(() => commands.syncSettings());
  };

  if (settings.value === null || engines === null) {
    return (
      <SettingsSection title="Sync">
        <p className="py-3 text-xs text-muted-foreground">{settings.error ?? "Reading…"}</p>
      </SettingsSection>
    );
  }
  const current = settings.value;
  const save = (next: SyncSettings_Serialize) => void settings.save(() => commands.setSyncSettings(next));
  const setValue = (engine: string, key: string, value: OptionValue) =>
    save({ ...current, options: { ...current.options, [engine]: { ...current.options[engine], [key]: value } } });

  return (
    // The anchor only once read, so a link waits for the full section (D80).
    <SettingsSection id={SYNC_SETTINGS} title="Sync">
      <SettingRow
        name="Engine"
        hint="The one “Sync to audio…” starts with; each sync can take another."
        disabled={settings.busy}
        onReset={current.engine === engines[0]?.id ? null : () => save({ ...current, engine: engines[0]?.id ?? "alass" })}
      >
        <SegmentedControl
          label="Engine"
          value={current.engine}
          options={engines.map((e) => ({ value: e.id, label: e.missing === null ? e.name : `${e.name} (not installed)` }))}
          disabled={settings.busy}
          onChange={(engine) => save({ ...current, engine })}
        />
      </SettingRow>
      <SettingRow
        name="Reject implausible sync"
        hint="Keeps the subtitle as it was when the cues moved by very different amounts. A sync that splits on purpose (e.g. a missing ad break) is refused too; turn this off for such files."
        disabled={settings.busy}
        onReset={current.rejectImplausible ? null : () => save({ ...current, rejectImplausible: true })}
      >
        <Switch
          checked={current.rejectImplausible}
          label="Reject implausible sync"
          disabled={settings.busy}
          onChange={(on) => save({ ...current, rejectImplausible: on })}
        />
      </SettingRow>
      <SileroRow onChanged={sileroChanged} />
      {engines.map((engine) =>
        engine.options.map((option) => {
          const value = current.options[engine.id]?.[option.key] ?? defaultOf(option);
          const fallback = defaultOf(option);
          return (
            <SettingRow
              key={`${engine.id}-${option.key}`}
              name={`${engine.name}: ${option.label}`}
              hint={option.hint ?? undefined}
              disabled={settings.busy}
              onReset={value === fallback ? null : () => setValue(engine.id, option.key, fallback)}
            >
              <OptionField
                option={option}
                value={value}
                label={`${engine.name}: ${option.label}`}
                disabled={settings.busy}
                onChange={(next) => setValue(engine.id, option.key, next)}
              />
            </SettingRow>
          );
        }),
      )}
      {settings.error && (
        <p role="alert" className="flex items-center gap-1.5 py-2 text-xs text-destructive">
          <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
          {settings.error}
        </p>
      )}
    </SettingsSection>
  );
}

/**
 * silero for ffsubsync (D70): on sets it up as a job (PyTorch for the CPU and silero into Muxo's
 * Python, shown here and in the bottom bar); off keeps the files. Without Muxo's Python it cannot
 * be switched on and says why.
 */
function SileroRow({ onChanged }: { onChanged: () => void }) {
  const status = useBackendValue(commands.sileroStatus, "The silero state");
  const { jobs } = useJobs();
  const job = latestSileroJob(jobs);
  const running = job !== undefined && (job.state === "queued" || job.state === "running");
  // When a setup ends, the state and the engines are read again. Only the end of a run counts, so
  // the callbacks are taken from a ref instead of starting the effect anew.
  const reread = useRef(() => {});
  useEffect(() => {
    reread.current = () => {
      void status.save(() => commands.sileroStatus());
      onChanged();
    };
  });
  const wasRunning = useRef(false);
  useEffect(() => {
    if (wasRunning.current && !running) reread.current();
    wasRunning.current = running;
  }, [running]);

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
          and silero into Muxo's Python (about 0.7 GB more on Windows, 0.9 GB on Linux); switching it off keeps them.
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
      return (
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
function DecimalField({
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
