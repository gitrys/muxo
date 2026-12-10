import { useState } from "react";
import { CircleAlert } from "lucide-react";
import type { Keywords, SubtitleKind } from "@/bindings";
import { useTitleCheck } from "@/hooks/use-title-check";
import { SUBTITLE_KINDS, samePart } from "@/lib/rule-draft";
import { ChipList } from "./chip-list";
import type { RulesEditorProps } from "./list-controls";
import { FIELD, NumberField, SettingRow, SettingsSection, Switch } from "./settings-form";

const KEYWORD_LISTS: { key: keyof Keywords; name: string; hint: string; placeholder: string }[] = [
  {
    key: "forced",
    name: "Forced",
    hint: "Titles containing one of these terms are forced subtitles (only the foreign parts of the dialogue).",
    placeholder: "Add, e.g. forced",
  },
  {
    key: "sdh",
    name: "SDH",
    hint: "Titles containing one of these terms are for the deaf and hard of hearing: subtitles become SDH, audio and subtitle tracks get the hearing-impaired flag.",
    placeholder: "Add, e.g. sdh, cc",
  },
  {
    key: "commentary",
    name: "Commentary",
    hint: "Titles containing one of these terms are commentary: subtitles become Commentary, audio and subtitle tracks get the commentary flag.",
    placeholder: "Add, e.g. commentary",
  },
];

function kindLabel(kind: SubtitleKind): string {
  return SUBTITLE_KINDS.find((k) => k.value === kind)?.label ?? kind;
}

/** Keywords for the kind of a subtitle, a field to try a title, and the forced-by-cues rule. */
export function SubtitleKindsEditor({ rules, defaults, disabled, onChange }: RulesEditorProps) {
  const setKeywords = (key: keyof Keywords, words: string[]) =>
    onChange((r) => ({ ...r, keywords: { ...r.keywords, [key]: words } }));
  const cues = rules.forcedByCues;
  return (
    <div className="flex flex-col gap-6">
      <SettingsSection
        id="subtitle-keywords"
        title="Keywords in the title"
        disabled={disabled}
        onReset={
          defaults !== null && !samePart(rules.keywords, defaults.keywords)
            ? () => onChange((r) => ({ ...r, keywords: defaults.keywords }))
            : null
        }
      >
        <p className="py-3 text-xs text-muted-foreground">
          A keyword can be several words and must appear as a whole phrase, ignoring case: “cc” matches “English CC”,
          not “Soccer”; “subtitles for the deaf” needs all four words in a row, “for” or “the” alone do not count.
          The order: forced (flag in the file, then keyword, then cue count), then SDH (flag, then keyword), then
          commentary (flag, then keyword); the first hint decides.
        </p>
        {KEYWORD_LISTS.map((list) => (
          <SettingRow key={list.key} name={list.name} hint={list.hint} stacked>
            <ChipList
              values={rules.keywords[list.key]}
              label={`${list.name} keywords`}
              placeholder={list.placeholder}
              emptyText="No keywords"
              disabled={disabled}
              onChange={(words) => setKeywords(list.key, words)}
            />
          </SettingRow>
        ))}
      </SettingsSection>

      <TitleTry keywords={rules.keywords} />

      <SettingsSection
        id="forced-by-cues"
        title="Forced by cue count"
        disabled={disabled}
        onReset={
          defaults !== null && !samePart(cues, defaults.forcedByCues)
            ? () => onChange((r) => ({ ...r, forcedByCues: defaults.forcedByCues }))
            : null
        }
      >
        <p className="py-3 text-xs text-muted-foreground">
          A subtitle with far fewer entries (cues) than the longest subtitle of the same language and format is
          likely forced. This applies after the forced flag and the forced keywords.
        </p>
        <SettingRow
          name="Detect forced subtitles by cue count"
          hint="Off: only the forced flag and the forced keywords make a subtitle forced."
        >
          <Switch
            checked={cues.enabled}
            label="Detect forced subtitles by cue count"
            disabled={disabled}
            onChange={(enabled) => onChange((r) => ({ ...r, forcedByCues: { ...r.forcedByCues, enabled } }))}
          />
        </SettingRow>
        <SettingRow
          name="At most this share of the longest subtitle"
          hint="Fewer cues than this share make a subtitle forced."
        >
          <span className="flex items-center gap-1.5 text-xs">
            <NumberField
              value={cues.maxPercent}
              label="At most this share of the longest subtitle, in percent"
              maxLength={3}
              disabled={disabled || !cues.enabled}
              onChange={(maxPercent) => onChange((r) => ({ ...r, forcedByCues: { ...r.forcedByCues, maxPercent } }))}
            />
            %
          </span>
        </SettingRow>
        <SettingRow
          name="Longest subtitle has at least"
          hint="Short clips prove nothing: below this many cues in the longest subtitle the rule does not apply."
        >
          <span className="flex items-center gap-1.5 text-xs">
            <NumberField
              value={cues.minReference}
              label="Longest subtitle has at least this many cues"
              maxLength={6}
              disabled={disabled || !cues.enabled}
              onChange={(minReference) =>
                onChange((r) => ({ ...r, forcedByCues: { ...r.forcedByCues, minReference } }))
              }
            />
            cues
          </span>
        </SettingRow>
      </SettingsSection>
    </div>
  );
}

/** Type a track title and see which kind the keywords above give it, and why. */
function TitleTry({ keywords }: { keywords: Keywords }) {
  const [title, setTitle] = useState("");
  const check = useTitleCheck(title, keywords);
  return (
    <SettingsSection title="Try a title">
      <SettingRow
        name="Subtitle title"
        hint="Shows the kind the keywords above give a subtitle with this title, also before saving. Only the title counts here; in a file, flags come first and the cue count can make a subtitle forced."
        stacked
      >
        <input
          type="text"
          aria-label="Subtitle title to try"
          placeholder="e.g. English Forced"
          className={`${FIELD} w-full max-w-sm`}
          value={title}
          onChange={(event) => setTitle(event.target.value)}
        />
        <p role="status" className="min-h-5 text-sm">
          {check.result && (
            <>
              <span className="font-semibold">{kindLabel(check.result.kind)}</span>
              <span className="text-muted-foreground">: {check.result.reason}</span>
            </>
          )}
        </p>
        {check.error && (
          <p role="alert" className="flex items-center gap-1.5 text-xs text-destructive">
            <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
            {check.error}
          </p>
        )}
      </SettingRow>
    </SettingsSection>
  );
}
