import { CircleAlert, LoaderCircle } from "lucide-react";
import type { FlagStyle, RemovedTracks, Theme } from "@/bindings";
import type { useAppearance } from "@/hooks/use-appearance";
import { DEFAULT_SCHEME, SCHEMES } from "@/themes";
import { SchemePicker } from "./scheme-picker";
import { SegmentedControl, SettingRow, SettingsSection } from "./settings-form";

const THEMES: { value: Theme; label: string }[] = [
  { value: "system", label: "System" },
  { value: "light", label: "Light" },
  { value: "dark", label: "Dark" },
];

const REMOVED: { value: RemovedTracks; label: string }[] = [
  { value: "expanded", label: "Expanded" },
  { value: "collapsed", label: "Collapsed" },
];

const FLAG_STYLES: { value: FlagStyle; label: string }[] = [
  { value: "letters", label: "Letters" },
  { value: "words", label: "Words" },
];

/**
 * Settings › Appearance (D32, D70): theme, colour scheme, how removed tracks and the flags show, saved on each
 * change.
 */
export function AppearanceSettings({ appearance }: { appearance: ReturnType<typeof useAppearance> }) {
  const current = appearance.appearance;
  if (current === null) {
    return appearance.error ? (
      <p role="alert" className="flex items-center gap-1.5 text-sm text-destructive">
        <CircleAlert className="h-4 w-4 shrink-0" aria-hidden />
        {appearance.error}
      </p>
    ) : (
      <p className="flex items-center gap-2 text-sm text-muted-foreground">
        <LoaderCircle className="h-4 w-4 animate-spin text-primary" aria-hidden />
        Loading…
      </p>
    );
  }
  const busy = appearance.busy;
  return (
    <div className="flex flex-col gap-6">
      {appearance.error && (
        <p role="alert" className="flex items-center gap-1.5 text-xs text-destructive">
          <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
          {appearance.error}
        </p>
      )}
      <SettingsSection title="Look">
        <SettingRow
          name="Theme"
          hint="System follows the light or dark setting of your computer."
          disabled={busy}
          onReset={current.theme === "system" ? null : () => void appearance.save({ ...current, theme: "system" })}
        >
          <SegmentedControl
            value={current.theme}
            options={THEMES}
            label="Theme"
            disabled={busy}
            onChange={(theme) => void appearance.save({ ...current, theme })}
          />
        </SettingRow>
        <SettingRow
          name="Color scheme"
          hint={SCHEMES.find((s) => s.id === current.scheme)?.description}
          stacked
          disabled={busy}
          onReset={
            current.scheme === DEFAULT_SCHEME
              ? null
              : () => void appearance.save({ ...current, scheme: DEFAULT_SCHEME })
          }
        >
          <SchemePicker
            value={current.scheme}
            dark={appearance.dark}
            disabled={busy}
            onChange={(scheme) => void appearance.save({ ...current, scheme })}
          />
        </SettingRow>
        <SettingRow
          name="Removed tracks"
          hint="How the track table shows the tracks a remux leaves out; a click on their group shows or hides them."
          disabled={busy}
          onReset={
            current.removedTracks === "expanded"
              ? null
              : () => void appearance.save({ ...current, removedTracks: "expanded" })
          }
        >
          <SegmentedControl
            value={current.removedTracks}
            options={REMOVED}
            label="Removed tracks"
            disabled={busy}
            onChange={(removedTracks) => void appearance.save({ ...current, removedTracks })}
          />
        </SettingRow>
        <SettingRow
          name="Flags"
          hint="How the track table shows the flags: one letter per column (D, F, HI, C, O, E), or a word per flag in one column, as in the old app."
          disabled={busy}
          onReset={
            current.flagStyle === "letters"
              ? null
              : () => void appearance.save({ ...current, flagStyle: "letters" })
          }
        >
          <SegmentedControl
            value={current.flagStyle}
            options={FLAG_STYLES}
            label="Flags"
            disabled={busy}
            onChange={(flagStyle) => void appearance.save({ ...current, flagStyle })}
          />
        </SettingRow>
      </SettingsSection>
      <SettingsSection title="Window">
        <p className="py-3 text-sm text-muted-foreground">
          Muxo keeps the size and place of its window when it closes and opens there again, maximized if it was. If that
          place is no longer on a screen, it opens in the middle.
        </p>
      </SettingsSection>
    </div>
  );
}
