import { ArrowRight, Plus } from "lucide-react";
import { Button } from "@/components/ui/button";
import { moveItem, removeAt, replaceAt, samePart } from "@/lib/rule-draft";
import { ItemActions, type RulesEditorProps } from "./list-controls";
import { FIELD, SettingsSection } from "./settings-form";

/**
 * Codes that count as another language (D158), e.g. Norwegian Bokmål `nb` as `no`, the code TMDB
 * gives. The first row that covers a track's code applies.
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
        A track whose file gives the code on the left gets the one on the right: the rules, the track names and the
        remux use it, and so does an original language with that code. A more specific code counts too (nb-NO becomes
        no-NO). A language you set by hand stays.
      </p>
      {mappings.length === 0 ? (
        <p className="py-3 text-sm text-muted-foreground">No rows: every code stays as the file gives it.</p>
      ) : (
        <ol className="flex flex-col divide-y divide-border">
          {mappings.map((mapping, index) => {
            const label = `same language ${index + 1}`;
            const set = (part: { from: string } | { to: string }) =>
              onChange((r) => ({
                ...r,
                languageMappings: replaceAt(r.languageMappings, index, { ...mapping, ...part }),
              }));
            return (
              <li key={index} className="flex flex-wrap items-center gap-2 py-2.5">
                <span className="w-5 text-right text-xs tabular-nums text-muted-foreground">{index + 1}.</span>
                <input
                  type="text"
                  aria-label={`Code in the file of ${label}`}
                  placeholder="e.g. nb"
                  spellCheck={false}
                  className={`${FIELD} w-20 font-mono`}
                  disabled={disabled}
                  value={mapping.from}
                  onChange={(event) => set({ from: event.target.value })}
                />
                <ArrowRight className="h-3.5 w-3.5 text-muted-foreground" aria-label="counts as" />
                <input
                  type="text"
                  aria-label={`Language it counts as, ${label}`}
                  placeholder="e.g. no"
                  spellCheck={false}
                  className={`${FIELD} w-20 font-mono`}
                  disabled={disabled}
                  value={mapping.to}
                  onChange={(event) => set({ to: event.target.value })}
                />
                <span className="flex-1" />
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
          onClick={() => onChange((r) => ({ ...r, languageMappings: [...r.languageMappings, { from: "", to: "" }] }))}
        >
          <Plus aria-hidden />
          Add row
        </Button>
      </div>
    </SettingsSection>
  );
}
