import { CircleAlert, LoaderCircle, Minus, Plus } from "lucide-react";
import type { FlagStyle, RemovedTracks, Theme } from "@/bindings";
import { Button } from "@/components/ui/button";
import type { useAppearance } from "@/hooks/use-appearance";
import { ZOOM, zoomLimit, type ZoomDirection } from "@/lib/zoom";
import { DEFAULT_SCHEME, SCHEMES } from "@/themes";
import { CustomLookSettings } from "./custom-look-settings";
import { CUSTOM_TILE, SchemePicker } from "./scheme-picker";
import { SegmentedControl, SettingRow, SettingsSection, Switch } from "./settings-form";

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
 * "− 110 % +" (D78, style guide "Stufenschalter"): one step per click, like a wheel notch. At a limit the button
 * stays focusable (aria-disabled), so the keyboard focus does not drop out when the limit is reached. Clicks while
 * a step is being saved count on from it (useAppearance.changeZoom).
 */
function ZoomStepper({ zoom, onStep }: { zoom: number; onStep: (direction: ZoomDirection) => void }) {
  const limit = zoomLimit(zoom);
  const button = (direction: ZoomDirection) => {
    const blocked = limit === (direction === "in" ? "max" : "min");
    return (
      <Button
        size="icon"
        variant="ghost"
        className="size-7 aria-disabled:cursor-default aria-disabled:opacity-50 aria-disabled:hover:bg-transparent"
        aria-label={direction === "in" ? "Zoom in" : "Zoom out"}
        title={direction === "in" ? "Zoom in" : "Zoom out"}
        aria-disabled={blocked}
        onClick={() => {
          if (!blocked) onStep(direction);
        }}
      >
        {direction === "in" ? <Plus aria-hidden /> : <Minus aria-hidden />}
      </Button>
    );
  };
  return (
    <span role="group" aria-label="Interface zoom" className="inline-flex items-center rounded-lg bg-muted p-0.5">
      {button("out")}
      <output aria-live="polite" className="w-14 text-center text-xs font-semibold tabular-nums">
        {zoom} %
      </output>
      {button("in")}
    </span>
  );
}

/**
 * Settings › Appearance (D32, D76, D77, D78): theme, colour scheme or Custom look, interface zoom, how removed
 * tracks and the flags show, whether removing asks first (D118), saved on each change.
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
          hint={
            current.custom.on
              ? "Colours of a scheme with your own font and corners."
              : SCHEMES.find((s) => s.id === current.scheme)?.description
          }
          stacked
          disabled={busy}
          onReset={
            current.scheme === DEFAULT_SCHEME && !current.custom.on
              ? null
              : () =>
                  void appearance.save({
                    ...current,
                    scheme: DEFAULT_SCHEME,
                    custom: { ...current.custom, on: false },
                  })
          }
        >
          {/* Custom keeps its choices while another scheme is chosen (D77). */}
          <SchemePicker
            value={current.custom.on ? CUSTOM_TILE : current.scheme}
            label="Color scheme"
            dark={appearance.dark}
            customBase={current.custom.base}
            disabled={busy}
            onChange={(choice) =>
              void appearance.save(
                choice === CUSTOM_TILE
                  ? { ...current, custom: { ...current.custom, on: true } }
                  : { ...current, scheme: choice, custom: { ...current.custom, on: false } },
              )
            }
          />
        </SettingRow>
        {current.custom.on && (
          <CustomLookSettings
            appearance={current}
            dark={appearance.dark}
            busy={busy}
            save={(next) => void appearance.save(next)}
          />
        )}
        <SettingRow
          name="Interface zoom"
          hint={`${ZOOM.min}–${ZOOM.max} %; also Ctrl + mouse wheel, Ctrl + plus / minus, Ctrl + 0 for ${ZOOM.default} %.`}
          onReset={current.zoom === ZOOM.default ? null : () => void appearance.changeZoom("reset")}
        >
          <ZoomStepper zoom={current.zoom} onStep={(direction) => void appearance.changeZoom(direction)} />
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
      <SettingsSection title="Motion">
        <SettingRow
          name="Animate changes"
          hint="A track that changes place in the track table glides there instead of jumping, also between kept and removed; rows that open fade in. Off when the system asks for less motion (Windows: Animation effects off)."
          disabled={busy}
          onReset={current.animations ? null : () => void appearance.save({ ...current, animations: true })}
        >
          <Switch
            checked={current.animations}
            label="Animate changes"
            disabled={busy}
            onChange={(animations) => void appearance.save({ ...current, animations })}
          />
        </SettingRow>
      </SettingsSection>
      <SettingsSection title="Links">
        <SettingRow
          name="Highlight link targets"
          hint="A link that opens another part of Muxo, such as the “Why” of a track or “Add a key”, frames what it opened for a moment, and the track again on the way back."
          disabled={busy}
          onReset={current.highlightLinks ? null : () => void appearance.save({ ...current, highlightLinks: true })}
        >
          <Switch
            checked={current.highlightLinks}
            label="Highlight link targets"
            disabled={busy}
            onChange={(highlightLinks) => void appearance.save({ ...current, highlightLinks })}
          />
        </SettingRow>
      </SettingsSection>
      <SettingsSection title="Questions">
        <SettingRow
          name="Ask before removing"
          hint="Removing a subtitle (in the Subtitles tab or at its track in Main), files from the list (menu or Delete key) or a server, and restoring the originals of several subtitles in the Subtitles tab, ask first. Off: it is removed at once. Edit in place and suspending a server while jobs run always ask."
          disabled={busy}
          onReset={current.confirmRemoval ? null : () => void appearance.save({ ...current, confirmRemoval: true })}
        >
          <Switch
            checked={current.confirmRemoval}
            label="Ask before removing"
            disabled={busy}
            onChange={(confirmRemoval) => void appearance.save({ ...current, confirmRemoval })}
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
