import { useState, type FormEvent } from "react";
import { ArrowRight, Plus, Trash2 } from "lucide-react";
import type { SubtitleDuplicates } from "@/bindings";
import { Button } from "@/components/ui/button";
import { addWords, moveItem, removeAt, replaceAt, samePart } from "@/lib/rule-draft";
import { ChipList } from "./chip-list";
import { ItemActions, type RulesEditorProps } from "./list-controls";
import { FIELD, SettingRow, SettingsSection } from "./settings-form";

/** Dub keywords, the format priority and the format names for duplicate subtitles (D25). */
export function DuplicatesEditor({ rules, defaults, disabled, onChange }: RulesEditorProps) {
  const duplicates = rules.subtitleDuplicates;
  const set = (part: Partial<SubtitleDuplicates>) =>
    onChange((r) => ({ ...r, subtitleDuplicates: { ...r.subtitleDuplicates, ...part } }));
  /** A reset for one field of the duplicates, while it differs from its default. */
  const resetOf = <K extends keyof SubtitleDuplicates>(key: K) =>
    defaults !== null && !samePart(duplicates[key], defaults.subtitleDuplicates[key])
      ? () => set({ [key]: defaults.subtitleDuplicates[key] })
      : undefined;

  return (
    <div className="flex flex-col gap-6">
      <SettingsSection title="Subtitles for a dub" disabled={disabled} onReset={resetOf("dubKeywords")}>
        <SettingRow
          name="Dub keywords"
          hint="Subtitles with one of these words in the title (as a whole word, ignoring case) are removed, unless you keep them by hand."
          stacked
        >
          <ChipList
            values={duplicates.dubKeywords}
            label="dub keywords"
            placeholder="Add, e.g. dubbed"
            emptyText="No keywords: no subtitle is removed for this"
            disabled={disabled}
            onChange={(dubKeywords) => set({ dubKeywords })}
          />
        </SettingRow>
      </SettingsSection>

      <SettingsSection title="Format priority" disabled={disabled} onReset={resetOf("formatPriority")}>
        <p className="py-3 text-xs text-muted-foreground">
          Of the subtitles the rules keep with the same name and language, only the one in the best format stays;
          formats not listed rank after the listed ones, and with equal rank the first in the file stays.
        </p>
        <FormatPriority
          formats={duplicates.formatPriority}
          disabled={disabled}
          onChange={(formatPriority) => set({ formatPriority })}
        />
      </SettingsSection>

      <SettingsSection title="Format names" disabled={disabled} onReset={resetOf("formats")}>
        <p className="py-3 text-xs text-muted-foreground">
          The codec as mkvmerge reports it (column “Codec” in the track table) and the format name the priority above
          uses. Codecs not listed keep mkvmerge’s name.
        </p>
        <FormatNames formats={duplicates.formats} disabled={disabled} onChange={(formats) => set({ formats })} />
      </SettingsSection>
    </div>
  );
}

function FormatPriority({
  formats,
  disabled,
  onChange,
}: {
  formats: string[];
  disabled: boolean;
  onChange: (formats: string[]) => void;
}) {
  const [typed, setTyped] = useState("");
  const add = (event: FormEvent) => {
    event.preventDefault();
    onChange(addWords(formats, typed));
    setTyped("");
  };
  return (
    <div className="flex flex-col gap-2 py-3">
      {formats.length === 0 ? (
        <p className="text-sm text-muted-foreground">No priority: of equal subtitles the first in the file stays.</p>
      ) : (
        <ol className="flex flex-col gap-1">
          {formats.map((format, index) => (
            <li key={format} className="flex items-center gap-2">
              <span className="w-5 text-right text-xs tabular-nums text-muted-foreground">{index + 1}.</span>
              <span className="min-w-0 flex-1 truncate text-sm">{format}</span>
              <ItemActions
                group="format"
                index={index}
                count={formats.length}
                label={`format ${format}`}
                disabled={disabled}
                onMove={(delta) => onChange(moveItem(formats, index, delta))}
                onRemove={() => onChange(removeAt(formats, index))}
              />
            </li>
          ))}
        </ol>
      )}
      <form onSubmit={add} className="flex items-center gap-1">
        <input
          type="text"
          aria-label="Add a format to the priority, several separated by commas"
          placeholder="Add, e.g. SRT"
          className={`${FIELD} w-36`}
          disabled={disabled}
          value={typed}
          onChange={(event) => setTyped(event.target.value)}
        />
        <Button type="submit" size="sm" variant="outline" className="h-7 px-2 text-xs" disabled={disabled || typed.trim() === ""}>
          Add
        </Button>
      </form>
    </div>
  );
}

function FormatNames({
  formats,
  disabled,
  onChange,
}: {
  formats: [string, string][];
  disabled: boolean;
  onChange: (formats: [string, string][]) => void;
}) {
  return (
    <div className="flex flex-col gap-2 py-3">
      {formats.length > 0 && (
        <div role="table" aria-label="Format names" className="flex flex-col gap-1">
          <div role="row" className="flex items-center gap-2 text-2xs font-semibold uppercase tracking-wider text-muted-foreground">
            <span role="columnheader" className="w-48">
              mkvmerge codec
            </span>
            <span className="w-4" aria-hidden />
            <span role="columnheader" className="w-32">
              Format
            </span>
          </div>
          {formats.map(([codec, format], index) => (
            <div role="row" key={index} className="flex items-center gap-2">
              <span role="cell">
                <input
                  type="text"
                  aria-label={`mkvmerge codec of row ${index + 1}`}
                  placeholder="e.g. HDMV PGS"
                  className={`${FIELD} w-48`}
                  disabled={disabled}
                  value={codec}
                  onChange={(event) => onChange(replaceAt(formats, index, [event.target.value, format]))}
                />
              </span>
              <ArrowRight className="h-4 w-4 shrink-0 text-muted-foreground" aria-hidden />
              <span role="cell">
                <input
                  type="text"
                  aria-label={`Format name of row ${index + 1}`}
                  placeholder="e.g. PGS"
                  className={`${FIELD} w-32`}
                  disabled={disabled}
                  value={format}
                  onChange={(event) => onChange(replaceAt(formats, index, [codec, event.target.value]))}
                />
              </span>
              <span role="cell">
                <Button
                  size="icon"
                  variant="ghost"
                  className="size-7"
                  aria-label={`Remove row ${index + 1} (${codec || "empty"})`}
                  title="Remove"
                  disabled={disabled}
                  onClick={() => onChange(removeAt(formats, index))}
                >
                  <Trash2 aria-hidden />
                </Button>
              </span>
            </div>
          ))}
        </div>
      )}
      <Button
        size="sm"
        variant="outline"
        className="h-7 self-start px-2 text-xs"
        disabled={disabled}
        onClick={() => onChange([...formats, ["", ""]])}
      >
        <Plus aria-hidden />
        Add format name
      </Button>
    </div>
  );
}
