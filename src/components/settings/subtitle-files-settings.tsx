import { useEffect, useState, type ReactNode } from "react";
import { CircleAlert } from "lucide-react";
import { commands, type HiRules_Serialize, type SubtitleFolder } from "@/bindings";
import { useSubtitleFiles } from "@/hooks/use-subtitle-files";
import { cueOutcome, EXAMPLE_CUES, ownCues } from "@/lib/hi-preview";
import { HI_RULES, SYNC_SETTINGS } from "@/lib/navigation";
import { cn } from "@/lib/utils";
import { FIELD, SegmentedControl, SettingRow, SettingsSection, Switch } from "./settings-form";
import { SyncSettings, useSyncSettings } from "./sync-settings";

type SubtitleFiles = ReturnType<typeof useSubtitleFiles>;

type Rules = HiRules_Serialize;
type Flag = { [K in keyof Rules]: Rules[K] extends boolean ? K : never }[keyof Rules];
type Text = { [K in keyof Rules]: Rules[K] extends string ? K : never }[keyof Rules];

const FOLDERS: { value: SubtitleFolder; label: string }[] = [
  { value: "nextToVideo", label: "Next to the video" },
  { value: "subfolder", label: "Subfolder _subtitles" },
];

/**
 * Settings › Files › Subtitle files (D66): where "Save as SRT" puts its files, and what "without
 * HI" removes, with a live preview of sample cues (and the user's own). Saved on each change.
 */
export function SubtitleFilesSettings() {
  const s = useSubtitleFiles();
  const sync = useSyncSettings();
  if (s.folder === null || s.rules === null) {
    return (
      <div className="flex flex-col gap-2">
        {s.error ? <ErrorLine text={s.error} /> : <p className="text-sm text-muted-foreground">Reading…</p>}
      </div>
    );
  }

  return (
    <div className="flex flex-col gap-6">
      {s.error && <ErrorLine text={s.error} />}
      <SettingsSection title="Saving">
        <SettingRow
          name="Save subtitles to"
          hint="Where “Save as SRT” puts its files. Next to the video, players such as mpv, Jellyfin and Kodi find them by themselves."
          disabled={s.busy}
          onReset={s.folder === "nextToVideo" ? null : () => void s.setFolder("nextToVideo")}
        >
          <SegmentedControl label="Save subtitles to" value={s.folder} options={FOLDERS} disabled={s.busy} onChange={(f) => void s.setFolder(f)} />
        </SettingRow>
      </SettingsSection>

      <HiRulesSections files={s} anchor={HI_RULES} />

      <HiPreview rules={s.rules} />

      <SyncSettings sync={sync} id={SYNC_SETTINGS} />
    </div>
  );
}

/**
 * The HI rules (D66) as sections, saved on each change: on this page and in the tools panel of
 * the Subtitles tab (D93), from the same state. `anchor`: the id a link opens them at (only here).
 */
export function HiRulesSections({ files: s, anchor }: { files: SubtitleFiles; anchor?: string }) {
  if (s.rules === null) return null;
  const rules = s.rules;
  const defaults = s.defaults;
  const set = (patch: Partial<Rules>) => void s.setRules({ ...rules, ...patch });
  const reset = <K extends keyof Rules>(key: K) =>
    defaults === null || rules[key] === defaults[key] ? null : () => set({ [key]: defaults[key] } as Partial<Rules>);
  const flag = (key: Flag, name: string, hint?: ReactNode, extra?: ReactNode) => (
    <SettingRow name={name} hint={hint} disabled={s.busy} onReset={reset(key)}>
      <span className="flex items-center gap-2">
        {extra}
        <Switch checked={rules[key]} label={name} disabled={s.busy} onChange={(on) => set({ [key]: on } as Partial<Rules>)} />
      </span>
    </SettingRow>
  );
  const text = (key: Text, label: string, width: string, maxLength: number) => (
    <DraftField
      key={`${key}-${rules[key]}`}
      value={rules[key]}
      label={label}
      width={width}
      maxLength={maxLength}
      disabled={s.busy}
      onCommit={(value) => set({ [key]: value } as Partial<Rules>)}
    />
  );

  return (
    <>
      <SettingsSection id={anchor} title="Remove text between">
        {flag("betweenSquare", "Brackets [ ]")}
        {flag("betweenRound", "Parentheses ( )")}
        {flag("betweenCurly", "Curly brackets { }")}
        {flag("betweenQuestion", "Question marks ? ?", "Only a cue that is all between them, never an ordinary question.")}
        {flag(
          "customPair",
          "Custom pair",
          "Text between these two, e.g. # … #.",
          <>
            {text("customOpen", "Custom opening delimiter", "w-12", 10)}
            <span className="text-xs text-muted-foreground">…</span>
            {text("customClose", "Custom closing delimiter", "w-12", 10)}
          </>,
        )}
        {flag("onlySeparateLine", "Only separate lines", "The pairs only count when they stand on a line of their own.")}
      </SettingsSection>

      <SettingsSection title="Line rules">
        {flag("beforeColon", "Remove text before a colon", "A speaker label: “JOHN: Hello” becomes “Hello”; clock times and links stay.")}
        {flag("colonOnlyUppercase", "… only if it is uppercase")}
        {flag("colonOnlySeparateLine", "… only on a line of its own")}
        {flag("uppercaseLines", "Remove lines in uppercase", "Except single letters and YES, NO, WHY, HI, OK.")}
        {flag(
          "contains",
          "Remove a cue that contains",
          "The whole cue goes. Several fragments separated by comma or semicolon.",
          text("containsFragments", "Fragments to match", "w-28", 200),
        )}
        {flag("onlyMusicSymbols", "Remove lines of music symbols only", "Lines with nothing but ♪ or ♫.")}
      </SettingsSection>

      <SettingsSection title="After removal">
        {flag("dropEmptyCues", "Drop cues left empty")}
        {flag("dropMusicOnlyCues", "Drop cues left with music symbols only")}
      </SettingsSection>
    </>
  );
}

/** A short text, saved when the field is left or Enter is pressed; Esc puts the saved value back. */
function DraftField({
  value,
  label,
  width,
  maxLength,
  disabled,
  onCommit,
}: {
  value: string;
  label: string;
  width: string;
  maxLength: number;
  disabled: boolean;
  onCommit: (value: string) => void;
}) {
  const [draft, setDraft] = useState(value);
  const commit = () => {
    if (draft !== value) onCommit(draft);
  };
  return (
    <input
      type="text"
      aria-label={label}
      maxLength={maxLength}
      className={cn(FIELD, width)}
      disabled={disabled}
      value={draft}
      onChange={(event) => setDraft(event.target.value)}
      onBlur={commit}
      onKeyDown={(event) => {
        if (event.key === "Enter") commit();
        if (event.key === "Escape") setDraft(value);
      }}
    />
  );
}

/** Sample cues and the user's own, before and after the rules as they stand now. */
function HiPreview({ rules }: { rules: Rules }) {
  const [own, setOwn] = useState("");
  const [results, setResults] = useState<string[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const cues = [...EXAMPLE_CUES, ...ownCues(own)];
  const key = JSON.stringify(cues);
  useEffect(() => {
    let active = true;
    const texts = JSON.parse(key) as string[];
    commands
      .removeHiPreview(texts, rules)
      .then((result) => {
        if (!active) return;
        if (result.status === "ok") {
          setResults(result.data);
          setError(null);
        } else setError(result.error.message);
      })
      .catch((e: unknown) => {
        if (active) setError(`The preview failed: ${String(e)}`);
      });
    return () => {
      active = false;
    };
  }, [key, rules]);

  return (
    <SettingsSection title="Preview">
      <div className="flex flex-col gap-3 py-3">
        {error && <ErrorLine text={error} />}
        <div role="table" aria-label="Cues before and after" className="text-xs">
          <div role="row" className="grid grid-cols-2 gap-4 border-b pb-1.5 text-muted-foreground">
            <span role="columnheader">Cue</span>
            <span role="columnheader">Without HI</span>
          </div>
          {cues.map((cue, i) => {
            const after = results?.[i] ?? null;
            const outcome = after === null ? null : cueOutcome(cue, after);
            return (
              <div key={`${i}-${cue}`} role="row" className="grid grid-cols-2 gap-4 border-b py-1.5 last:border-b-0">
                <span role="cell" className="whitespace-pre-wrap select-text text-muted-foreground">
                  {cue}
                </span>
                <span role="cell" className="whitespace-pre-wrap select-text">
                  {outcome === "removed" ? (
                    <span className="italic text-muted-foreground">removed</span>
                  ) : (
                    <>
                      {after ?? "…"}
                      {outcome === "kept" && <span className="ml-2 text-muted-foreground">(unchanged)</span>}
                    </>
                  )}
                </span>
              </div>
            );
          })}
        </div>
        <label className="flex flex-col gap-1 text-xs font-medium">
          Try your own cues (separate cues by an empty line)
          <textarea
            className={cn(FIELD, "h-20 w-full resize-y py-1.5 font-normal")}
            value={own}
            maxLength={2000}
            onChange={(event) => setOwn(event.target.value)}
          />
        </label>
      </div>
    </SettingsSection>
  );
}

function ErrorLine({ text }: { text: string }) {
  return (
    <p role="alert" className="flex items-center gap-1.5 text-xs text-destructive">
      <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
      <span className="select-text">{text}</span>
    </p>
  );
}
