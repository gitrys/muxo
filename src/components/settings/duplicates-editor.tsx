import { Info } from "lucide-react";
import type { SubtitleDuplicates } from "@/bindings";
import { useSeenValues } from "@/hooks/use-seen-values";
import { samePart, sharedFormats } from "@/lib/rule-draft";
import { unnamedCodecs } from "@/lib/seen-values";
import { ChipList } from "./chip-list";
import type { RulesEditorProps } from "./list-controls";
import { PairTable, textFrom } from "./pair-table";
import { RankedList } from "./ranked-list";
import { SeenWithoutName } from "./seen-without-name";
import { SettingRow, SettingsSection } from "./settings-form";

/** Words that remove a subtitle (D25), the subtitle formats, best first (D45), for duplicate
 * subtitles, and the audio formats, best first, for "Best only" (D184). */
export function DuplicatesEditor({ rules, defaults, disabled, onChange }: RulesEditorProps) {
  const duplicates = rules.subtitleDuplicates;
  // Subtitle codecs seen in analysed files, for "Seen without a name" (D46).
  const seen = useSeenValues();
  const set = (part: Partial<SubtitleDuplicates>) =>
    onChange((r) => ({ ...r, subtitleDuplicates: { ...r.subtitleDuplicates, ...part } }));
  /** A reset for one field of the duplicates, while it differs from its default. */
  const resetOf = <K extends keyof SubtitleDuplicates>(key: K) =>
    defaults !== null && !samePart(duplicates[key], defaults.subtitleDuplicates[key])
      ? () => set({ [key]: defaults.subtitleDuplicates[key] })
      : null;
  const audioFormats = rules.audioFormats;
  const resetAudio =
    defaults !== null && !samePart(audioFormats, defaults.audioFormats)
      ? () => onChange((r) => ({ ...r, audioFormats: defaults.audioFormats }))
      : null;
  const setAudio = (formats: string[]) => onChange((r) => ({ ...r, audioFormats: formats }));

  return (
    <div className="flex flex-col gap-6">
      <SettingsSection id="dub-subtitles" title="Remove by title" disabled={disabled} onReset={resetOf("dubKeywords")}>
        <SettingRow
          name="Words that remove a subtitle"
          hint="Subtitles whose title contains one of these terms (as a whole word or phrase, ignoring case) are removed, unless you keep them by hand. E.g. subtitles made for a dub (“dubbed”), which follow the dubbed audio instead of translating the original."
          stacked
        >
          <ChipList
            values={duplicates.dubKeywords}
            label="words that remove a subtitle"
            placeholder="Add, e.g. dubbed"
            emptyText="No keywords: no subtitle is removed for this"
            disabled={disabled}
            onChange={(dubKeywords) => set({ dubKeywords })}
          />
        </SettingRow>
      </SettingsSection>

      <SettingsSection id="subtitle-formats" title="Subtitle formats" disabled={disabled} onReset={resetOf("formats")}>
        <p className="py-3 text-xs text-muted-foreground">
          The codec as mkvmerge reports it and its format, best first. The track table shows the format under “Type”.
          Of the subtitles the rules keep with the same name and language, only the one in the best format stays;
          codecs not listed keep mkvmerge’s name and rank after the listed ones, and with equal rank the first in the
          file stays.
        </p>
        <div className="flex flex-wrap items-start gap-x-10">
          <PairTable
            rows={duplicates.formats}
            label="Subtitle formats"
            from={{ header: "mkvmerge codec", placeholder: "e.g. HDMV PGS", width: "w-48" }}
            to={{ header: "Format", placeholder: "e.g. PGS", width: "w-32" }}
            addLabel="Add format"
            emptyRow={["", ""]}
            renderFrom={textFrom(disabled)}
            disabled={disabled}
            ranked="subtitle-format"
            onChange={(formats) => set({ formats })}
          />
          <SeenWithoutName
            items={unnamedCodecs(seen.values, duplicates.formats, ["subtitles"])}
            what="subtitle codec"
            anySeen={seen.values.length > 0}
            error={seen.error}
            disabled={disabled}
            onAdd={(value) => set({ formats: [...duplicates.formats, [value, ""]] })}
            onForget={seen.forget}
          />
        </div>
        {sharedFormats(duplicates.formats).map(({ format, rows }) => (
          <p key={format.toLowerCase()} className="flex items-center gap-1.5 pb-3 text-xs text-muted-foreground">
            <Info className="h-3.5 w-3.5 shrink-0" aria-hidden />
            {format} is on rows {rows.join(" and ")}: the rank of row {rows[0]} counts for all of them.
          </p>
        ))}
      </SettingsSection>

      <SettingsSection id="audio-formats" title="Audio formats" disabled={disabled} onReset={resetAudio}>
        <p className="py-3 text-xs text-muted-foreground">
          The order for “Best only” on an audio slot, best first, as the track table names the format (with Atmos or
          DTS:X added). Of two copies of the same sound in the slot, the one higher up stays; with the same format the
          one with more channels, then the first in the file. A format not listed is never removed and removes nothing.
        </p>
        <div className="flex flex-wrap items-start gap-x-10">
          <RankedList
            rows={audioFormats}
            label="Audio formats"
            header="Format"
            placeholder="e.g. E-AC-3 Atmos"
            addLabel="Add format"
            group="audio-format"
            disabled={disabled}
            onChange={setAudio}
          />
          <SeenWithoutName
            title="Seen, not ranked"
            addHint="Add a row for it; then move it to its place"
            items={unnamedCodecs(
              seen.values,
              audioFormats.map((f): [string, string] => [f, f]),
              ["audio"],
            )}
            what="audio codec"
            anySeen={seen.values.length > 0}
            error={seen.error}
            disabled={disabled}
            onAdd={(value) => setAudio([...audioFormats, value])}
            onForget={seen.forget}
          />
        </div>
      </SettingsSection>
    </div>
  );
}

