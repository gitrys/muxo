import { Plus } from "lucide-react";
import { Button } from "@/components/ui/button";
import { moveItem, removeAt, replaceAt, samePart } from "@/lib/rule-draft";
import { ChipList } from "./chip-list";
import { ItemActions, type RulesEditorProps } from "./list-controls";
import { FIELD, SettingsSection } from "./settings-form";

/**
 * Codes that count as one language (D158), one row per language: e.g. Norwegian `no`, the code
 * TMDB gives, with the written forms `nb` and `nn`. The first row with a code that covers a
 * track's code applies.
 */
export function LanguageMappingEditor({ rules, defaults, disabled, onChange }: RulesEditorProps) {
  const mappings = rules.languageMappings;
  return (
    <SettingsSection
      id="language-mappings"
      title="Same language"
      disabled={disabled}
      onReset={
        defaults !== null && !samePart(mappings, defaults.languageMappings)
          ? () => onChange((r) => ({ ...r, languageMappings: defaults.languageMappings }))
          : null
      }
    >
      <p className="py-3 text-xs text-muted-foreground">
        For tracks whose file does give a language, unlike the rules above: a track with one of the codes on the right
        gets the language on the left. The rules, the track names and the remux use it, and so does an original
        language with such a code. A more specific code counts too (nb-NO becomes no-NO). A language you set by hand
        stays.
      </p>
      {mappings.length === 0 ? (
        <p className="py-3 text-sm text-muted-foreground">No rows: every code stays as the file gives it.</p>
      ) : (
        <ol className="flex flex-col divide-y divide-border">
          {mappings.map((mapping, index) => {
            const label = `same language ${index + 1}`;
            return (
              <li key={index} className="flex flex-wrap items-start gap-2 py-2.5">
                <span className="w-5 pt-1.5 text-right text-xs tabular-nums text-muted-foreground">{index + 1}.</span>
                <input
                  type="text"
                  aria-label={`Language of ${label}`}
                  placeholder="e.g. no"
                  spellCheck={false}
                  className={`${FIELD} w-20`}
                  disabled={disabled}
                  value={mapping.language}
                  onChange={(event) =>
                    onChange((r) => ({
                      ...r,
                      languageMappings: replaceAt(r.languageMappings, index, {
                        ...mapping,
                        language: event.target.value,
                      }),
                    }))
                  }
                />
                <div className="min-w-0 flex-1">
                  <ChipList
                    values={mapping.codes}
                    label={`codes that count as the language of ${label}`}
                    placeholder="Add, e.g. nb, nn"
                    emptyText="No codes: changes nothing"
                    disabled={disabled}
                    onChange={(codes) =>
                      onChange((r) => ({
                        ...r,
                        languageMappings: replaceAt(r.languageMappings, index, { ...mapping, codes }),
                      }))
                    }
                  />
                </div>
                <ItemActions
                  group="mapping"
                  index={index}
                  count={mappings.length}
                  label={label}
                  disabled={disabled}
                  onMove={(delta) =>
                    onChange((r) => ({ ...r, languageMappings: moveItem(r.languageMappings, index, delta) }))
                  }
                  onRemove={() => onChange((r) => ({ ...r, languageMappings: removeAt(r.languageMappings, index) }))}
                />
              </li>
            );
          })}
        </ol>
      )}
      <div className="py-3">
        <Button
          size="sm"
          variant="outline"
          className="h-7 px-2 text-xs"
          disabled={disabled}
          onClick={() =>
            onChange((r) => ({ ...r, languageMappings: [...r.languageMappings, { language: "", codes: [] }] }))
          }
        >
          <Plus aria-hidden />
          Add row
        </Button>
      </div>
    </SettingsSection>
  );
}
