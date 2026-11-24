import { Plus } from "lucide-react";
import { Button } from "@/components/ui/button";
import { moveItem, removeAt, replaceAt, samePart } from "@/lib/rule-draft";
import { ChipList } from "./chip-list";
import { ItemActions, type RulesEditorProps } from "./list-controls";
import { FIELD, SettingsSection } from "./settings-form";

/** Ordered rules: a language and the title words that give it (D25). The first match wins. */
export function LanguageCorrectionEditor({ rules, defaults, disabled, onChange }: RulesEditorProps) {
  const corrections = rules.languageCorrections;
  return (
    <SettingsSection
      id="language-corrections"
      title="Rules, first match wins"
      disabled={disabled}
      onReset={
        defaults !== null && !samePart(corrections, defaults.languageCorrections)
          ? () => onChange((r) => ({ ...r, languageCorrections: defaults.languageCorrections }))
          : null
      }
    >
      <p className="py-3 text-xs text-muted-foreground">
        Only for audio and subtitle tracks whose file gives no language (“und”); a language in the file always stays,
        and video tracks never change. The first rule with one of its words in the title (as a whole word, ignoring
        case) gives the language.
      </p>
      {corrections.length === 0 ? (
        <p className="py-3 text-sm text-muted-foreground">No rules: track languages are never taken from titles.</p>
      ) : (
        <ol className="flex flex-col divide-y divide-border">
          {corrections.map((correction, index) => {
            const label = `language correction ${index + 1}`;
            return (
              <li key={index} className="flex flex-wrap items-start gap-2 py-2.5">
                <span className="w-5 pt-1.5 text-right text-xs tabular-nums text-muted-foreground">{index + 1}.</span>
                <input
                  type="text"
                  aria-label={`Language code of ${label}`}
                  placeholder="e.g. en"
                  className={`${FIELD} w-20`}
                  disabled={disabled}
                  value={correction.language}
                  onChange={(event) =>
                    onChange((r) => ({
                      ...r,
                      languageCorrections: replaceAt(r.languageCorrections, index, {
                        ...correction,
                        language: event.target.value,
                      }),
                    }))
                  }
                />
                <div className="min-w-0 flex-1">
                  <ChipList
                    values={correction.keywords}
                    label={`words of ${label}`}
                    placeholder="Add, e.g. english, eng"
                    emptyText="No words: matches nothing"
                    disabled={disabled}
                    onChange={(keywords) =>
                      onChange((r) => ({
                        ...r,
                        languageCorrections: replaceAt(r.languageCorrections, index, { ...correction, keywords }),
                      }))
                    }
                  />
                </div>
                <ItemActions
                  group="correction"
                  index={index}
                  count={corrections.length}
                  label={label}
                  disabled={disabled}
                  onMove={(delta) =>
                    onChange((r) => ({ ...r, languageCorrections: moveItem(r.languageCorrections, index, delta) }))
                  }
                  onRemove={() =>
                    onChange((r) => ({ ...r, languageCorrections: removeAt(r.languageCorrections, index) }))
                  }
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
            onChange((r) => ({ ...r, languageCorrections: [...r.languageCorrections, { language: "", keywords: [] }] }))
          }
        >
          <Plus aria-hidden />
          Add rule
        </Button>
      </div>
    </SettingsSection>
  );
}
