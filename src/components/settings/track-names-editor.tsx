import { useState, type ReactNode } from "react";
import { ArrowRight, CircleAlert } from "lucide-react";
import type { Naming, SubtitleTemplates } from "@/bindings";
import { useNamePreview } from "@/hooks/use-name-preview";
import { useSeenValues } from "@/hooks/use-seen-values";
import { nextChannelCount, samePart, videoChoiceOf, type VideoChoice } from "@/lib/rule-draft";
import { unnamedChannels, unnamedCodecs } from "@/lib/seen-values";
import { LanguageInNames } from "./language-in-names";
import type { RulesEditorProps } from "./list-controls";
import { PairTable, textFrom } from "./pair-table";
import { SeenWithoutName } from "./seen-without-name";
import { FIELD, NumberField, SegmentedControl, SettingRow, SettingsSection, TemplateField } from "./settings-form";

const VIDEO_CHOICES: { value: VideoChoice; label: string }[] = [
  { value: "fileName", label: "File name" },
  { value: "template", label: "Template" },
  { value: "keep", label: "Keep" },
];

/** The placeholders of a subtitle template (`rules::SUBTITLE_PLACEHOLDERS`). */
const SUBTITLE_PLACEHOLDERS = ["language", "format"] as const;

const SUBTITLE_TEMPLATES: { key: keyof SubtitleTemplates; name: string; placeholder: string }[] = [
  { key: "forced", name: "Forced", placeholder: "e.g. Forced {language}" },
  { key: "full", name: "Full", placeholder: "e.g. {language}" },
  { key: "sdh", name: "SDH", placeholder: "e.g. SDH {language}" },
  { key: "commentary", name: "Commentary", placeholder: "e.g. Commentary {language}" },
];

/** Templates and tables for the names the rules give tracks (D24), with a preview of the result. */
export function TrackNamesEditor({ rules, defaults, disabled, onChange }: RulesEditorProps) {
  const naming = rules.naming;
  // Channel counts and codecs seen in analysed files, for "Seen without a name" (D46).
  const seen = useSeenValues();
  const setNaming = (part: Partial<Naming>) => onChange((r) => ({ ...r, naming: { ...r.naming, ...part } }));
  /** A reset for one part of the naming, while it differs from its default. */
  const resetOf = <K extends keyof Naming>(key: K) =>
    defaults !== null && !samePart(naming[key], defaults.naming[key])
      ? () => setNaming({ [key]: defaults.naming[key] })
      : null;
  // The template typed last, so switching to "File name" and back keeps it.
  const [lastTemplate, setLastTemplate] = useState(
    typeof naming.video === "object" ? naming.video.template : "{language}",
  );

  return (
    <div className="flex flex-col gap-6">
      <NamePreview naming={naming} />

      <SettingsSection id="video-name" title="Video track" disabled={disabled} onReset={resetOf("video")}>
        <SettingRow
          name="Name"
          hint="File name: the file name without its extension. Template: your own, with {language}. Keep: the name in the file stays."
        >
          <SegmentedControl
            value={videoChoiceOf(naming.video)}
            options={VIDEO_CHOICES}
            label="Name of the video track"
            disabled={disabled}
            onChange={(choice) =>
              setNaming({ video: choice === "template" ? { template: lastTemplate } : choice })
            }
          />
        </SettingRow>
        {typeof naming.video === "object" && (
          <SettingRow name="Template" hint="Placeholder: {language}. Empty: the video track gets no name.">
            <input
              type="text"
              aria-label="Video template"
              placeholder="e.g. {language}"
              className={`${FIELD} w-64`}
              disabled={disabled}
              value={naming.video.template}
              onChange={(event) => {
                setLastTemplate(event.target.value);
                setNaming({ video: { template: event.target.value } });
              }}
            />
          </SettingRow>
        )}
      </SettingsSection>

      <SettingsSection id="audio-names" title="Audio tracks" disabled={disabled} onReset={resetOf("audio")}>
        <SettingRow
          name="Template"
          hint="Placeholders: {language} (the track's language), {type} (SDH and Commentary, from flags or keywords), {codec} (see Codec names), {channels} (see Channel names). Empty: audio tracks get no name."
          stacked
        >
          <input
            type="text"
            aria-label="Audio template"
            placeholder="e.g. {language} {type} {codec} {channels}"
            className={`${FIELD} w-full max-w-md`}
            disabled={disabled}
            value={naming.audio}
            onChange={(event) => setNaming({ audio: event.target.value })}
          />
        </SettingRow>
      </SettingsSection>

      <SettingsSection id="subtitle-names" title="Subtitles" disabled={disabled} onReset={resetOf("subtitles")}>
        <p className="py-3 text-xs text-muted-foreground">
          One template per kind of subtitle (see Subtitle kinds). Placeholders: {"{language}"}, and {"{format}"}: SRT,
          ASS, PGS or VobSub, as named under Duplicates and dubs › Subtitle formats. Empty: such subtitles get no
          name.
        </p>
        {SUBTITLE_TEMPLATES.map((entry) => (
          <SettingRow key={entry.key} name={entry.name}>
            <TemplateField
              label={`${entry.name} subtitle template`}
              placeholder={entry.placeholder}
              className="w-64"
              placeholders={SUBTITLE_PLACEHOLDERS}
              disabled={disabled}
              value={naming.subtitles[entry.key]}
              onChange={(value) => setNaming({ subtitles: { ...naming.subtitles, [entry.key]: value } })}
            />
          </SettingRow>
        ))}
      </SettingsSection>

      <LanguageInNames
        naming={naming}
        defaults={defaults?.naming ?? null}
        disabled={disabled}
        onChange={setNaming}
      />

      <SettingsSection id="channel-names" title="Channel names" disabled={disabled} onReset={resetOf("channels")}>
        <p className="py-3 text-xs text-muted-foreground">
          What {"{channels}"} and the column “Ch.” of the track table show for a channel count. Counts not listed show as
          “N ch”.
        </p>
        <div className="flex flex-wrap items-start gap-x-10">
          <PairTable
            rows={naming.channels}
            label="Channel names"
            from={{ header: "Channels", placeholder: "6", width: "w-20" }}
            to={{ header: "Name", placeholder: "e.g. 5.1", width: "w-32" }}
            addLabel="Add channel name"
            emptyRow={[nextChannelCount(naming.channels), ""]}
            renderFrom={(value, props, set) => (
              <NumberField value={value} label={props.ariaLabel} maxLength={2} disabled={disabled} onChange={set} />
            )}
            disabled={disabled}
            onChange={(channels) => setNaming({ channels })}
          />
          <SeenWithoutName
            items={unnamedChannels(seen.values, naming.channels)}
            what="channel count"
            anySeen={seen.values.length > 0}
            error={seen.error}
            disabled={disabled}
            onAdd={(value) => setNaming({ channels: [...naming.channels, [Number(value), ""]] })}
            onForget={seen.forget}
          />
        </div>
      </SettingsSection>

      {/* One list per kind (D92): a name for a video codec never applies to audio, and back. */}
      <CodecNames
        kind="video"
        rows={naming.videoCodecs}
        intro={
          <>
            What the track table shows under “Type” for a video track: the codec as mkvmerge reports it (in the tooltip
            there) and its name. Video codecs not listed keep mkvmerge’s name.
          </>
        }
        placeholders={["e.g. HEVC/H.265/MPEG-H", "e.g. HEVC"]}
        seen={seen}
        disabled={disabled}
        onReset={resetOf("videoCodecs")}
        onChange={(videoCodecs) => setNaming({ videoCodecs })}
      />
      <CodecNames
        kind="audio"
        rows={naming.audioCodecs}
        intro={
          <>
            What {"{codec}"} and the track table (under “Type”) show for an audio track: the codec as mkvmerge reports it
            (in the tooltip there) and its name. Audio codecs not listed keep mkvmerge’s name.
          </>
        }
        placeholders={["e.g. E-AC-3", "e.g. EAC3"]}
        seen={seen}
        disabled={disabled}
        onReset={resetOf("audioCodecs")}
        onChange={(audioCodecs) => setNaming({ audioCodecs })}
      />
    </div>
  );
}

/** The names of one kind's codecs (D92), with the codecs of that kind seen without a name (D46). */
function CodecNames({
  kind,
  rows,
  intro,
  placeholders,
  seen,
  disabled,
  onReset,
  onChange,
}: {
  kind: "video" | "audio";
  rows: [string, string][];
  intro: ReactNode;
  /** For the codec and the name of an empty row. */
  placeholders: [string, string];
  seen: ReturnType<typeof useSeenValues>;
  disabled: boolean;
  onReset: (() => void) | null;
  onChange: (rows: [string, string][]) => void;
}) {
  const title = kind === "video" ? "Video codec names" : "Audio codec names";
  return (
    <SettingsSection title={title} disabled={disabled} onReset={onReset}>
      <p className="py-3 text-xs text-muted-foreground">{intro}</p>
      <div className="flex flex-wrap items-start gap-x-10">
        <PairTable
          rows={rows}
          label={title}
          from={{ header: "mkvmerge codec", placeholder: placeholders[0], width: "w-48" }}
          to={{ header: "Name", placeholder: placeholders[1], width: "w-32" }}
          addLabel={`Add ${kind} codec name`}
          emptyRow={["", ""]}
          renderFrom={textFrom(disabled)}
          disabled={disabled}
          onChange={onChange}
        />
        <SeenWithoutName
          items={unnamedCodecs(seen.values, rows, [kind])}
          what={`${kind} codec`}
          anySeen={seen.values.length > 0}
          error={seen.error}
          disabled={disabled}
          onAdd={(value) => onChange([...rows, [value, ""]])}
          onForget={seen.forget}
        />
      </div>
    </SettingsSection>
  );
}

/** The names of an example file's tracks with the draft's naming, made by the backend. */
function NamePreview({ naming }: { naming: Naming }) {
  const preview = useNamePreview(naming);
  return (
    <SettingsSection title="Preview">
      <p className="py-3 text-xs text-muted-foreground">
        The names the rules below give the tracks of an example file, “Example Movie (2020).mkv”, also before saving.
        Only the names are shown; which tracks a file keeps depends on the profiles.
      </p>
      {preview.error ? (
        <p role="alert" className="flex items-center gap-1.5 py-3 text-xs text-destructive">
          <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
          {preview.error}
        </p>
      ) : (
        <ul role="status" aria-label="Name preview" className="flex flex-col gap-1 py-3">
          {(preview.rows ?? []).map((row) => (
            <li key={row.track} className="flex flex-wrap items-center gap-2 text-sm">
              <span className="w-80 shrink-0 text-xs text-muted-foreground">{row.track}</span>
              <ArrowRight className="h-3.5 w-3.5 shrink-0 text-muted-foreground" aria-hidden />
              {row.name === null ? (
                <span className="text-muted-foreground italic">no name</span>
              ) : (
                <span className="select-text font-medium">{row.name}</span>
              )}
            </li>
          ))}
        </ul>
      )}
    </SettingsSection>
  );
}
