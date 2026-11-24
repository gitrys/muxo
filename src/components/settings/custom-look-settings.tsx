import type { Appearance_Serialize, ColorScheme, CustomLook } from "@/bindings";
import { cn } from "@/lib/utils";
import { DEFAULT_SCHEME, FONT_OPTIONS, PILLS_OPTIONS, RADIUS_OPTIONS, schemeClassName } from "@/themes";
import { SchemePicker, TilePicker } from "./scheme-picker";
import { FIELD, SegmentedControl, SettingRow } from "./settings-form";

/** Defaults of the Custom choices: the first option of each list (src/themes/index.ts). */
const DEFAULTS = {
  base: DEFAULT_SCHEME,
  font: FONT_OPTIONS[0].id,
  radius: RADIUS_OPTIONS[0].id,
  pills: PILLS_OPTIONS[0].id,
} as const;

/**
 * A corner of a small square with the option's --radius. "As scheme" reads --radius inside the base scheme's
 * class, so it shows that scheme's own corner (src/index.css shields previews from the Custom choices); in the
 * version that shows now, or the line would take the other version's colour.
 */
function CornerPreview({ value, base, dark }: { value?: string; base: ColorScheme; dark: boolean }) {
  const corner = (
    <span
      aria-hidden
      className="block h-3.5 w-3.5 border-t-2 border-l-2 border-foreground/70"
      style={{ borderTopLeftRadius: value ?? "var(--radius)" }}
    />
  );
  return value ? corner : <span className={cn(schemeClassName(base), dark && "dark")}>{corner}</span>;
}

/**
 * The rows of Settings › Appearance while the Custom look is on (D71). Its values stay when another scheme is
 * chosen. Each row saves at once and has its own "Reset".
 */
export function CustomLookSettings({
  appearance,
  dark,
  busy,
  save,
}: {
  appearance: Appearance_Serialize;
  dark: boolean;
  busy: boolean;
  save: (next: Appearance_Serialize) => void;
}) {
  const custom = appearance.custom;
  const set = (change: Partial<CustomLook>) => save({ ...appearance, custom: { ...custom, ...change } });
  const reset = <K extends keyof typeof DEFAULTS>(key: K) =>
    custom[key] === DEFAULTS[key] ? null : () => set({ [key]: DEFAULTS[key] });

  return (
    <>
      <SettingRow
        name="Base colours"
        hint="Colours of this scheme, in the light or dark version chosen above."
        stacked
        disabled={busy}
        onReset={reset("base")}
      >
        <SchemePicker<ColorScheme>
          value={custom.base}
          label="Base colours"
          dark={dark}
          disabled={busy}
          onChange={(base) => set({ base })}
        />
      </SettingRow>
      <SettingRow
        name="Font"
        hint="Fonts that come with Windows; a missing font shows the system font."
        disabled={busy}
        onReset={reset("font")}
      >
        <select
          aria-label="Font"
          className={cn(FIELD, "w-56")}
          disabled={busy}
          value={custom.font}
          onChange={(event) => {
            const font = FONT_OPTIONS.find((option) => option.id === event.target.value)?.id;
            if (font) set({ font });
          }}
        >
          {FONT_OPTIONS.map((option) => (
            <option
              key={option.id}
              value={option.id}
              style={option.family ? { fontFamily: `"${option.family}", var(--font-sans-system)` } : undefined}
            >
              {option.label}
            </option>
          ))}
        </select>
      </SettingRow>
      <SettingRow
        name="Corners"
        hint="Buttons, fields, cards and dialogs."
        stacked
        disabled={busy}
        onReset={reset("radius")}
      >
        <TilePicker
          label="Corners"
          value={custom.radius}
          disabled={busy}
          onChange={(radius) => set({ radius })}
          tiles={RADIUS_OPTIONS.map((option) => ({
            value: option.id,
            label: option.label,
            title: option.description,
            preview: <CornerPreview value={option.value} base={custom.base} dark={dark} />,
          }))}
        />
      </SettingRow>
      <SettingRow
        name="Chips and pills"
        hint="Chips, badges, progress bars and switches; status dots stay round."
        disabled={busy}
        onReset={reset("pills")}
      >
        <SegmentedControl
          label="Chips and pills"
          value={custom.pills}
          disabled={busy}
          options={PILLS_OPTIONS.map((option) => ({ value: option.id, label: option.label }))}
          onChange={(pills) => set({ pills })}
        />
      </SettingRow>
    </>
  );
}
