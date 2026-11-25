import { useEffect, useState } from "react";
import { CircleAlert } from "lucide-react";
import {
  commands,
  type EngineInfo_Serialize,
  type EngineOption_Serialize,
  type OptionValue,
  type SyncSettings_Serialize,
} from "@/bindings";
import { useBackendValue } from "@/hooks/use-backend-value";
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
  }, []);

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
