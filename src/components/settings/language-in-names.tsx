import { useState } from "react";
import { ChevronDown, ChevronRight, CircleAlert } from "lucide-react";
import type { LanguageNamePreview, LanguageNameReason, Naming, Naming_Serialize } from "@/bindings";
import { Button } from "@/components/ui/button";
import { useLanguageNamePreview } from "@/hooks/use-language-name-preview";
import { samePart } from "@/lib/rule-draft";
import { ChipList } from "./chip-list";
import { SettingRow, SettingsSection, Switch } from "./settings-form";

const REASONS: Record<LanguageNameReason, string> = {
  noRegion: "No region: the script stays",
  regionLeftOut: "Region left out",
  listed: "Listed: the region stays",
  switchedOff: "Switched off: every region stays",
};

/**
 * Whether `{language}` shows a region (D179): the switch "Region only when needed", the languages
 * that always show theirs, and, opened, what is kept with the codes of the files in the list.
 */
export function LanguageInNames({
  naming,
  defaults,
  disabled,
  onChange,
}: {
  naming: Naming_Serialize;
  defaults: Naming_Serialize | null;
  disabled: boolean;
  onChange: (part: Partial<Naming>) => void;
}) {
  const [open, setOpen] = useState(false);
  const changed =
    defaults !== null &&
    (naming.regionsOnlyWhenNeeded !== defaults.regionsOnlyWhenNeeded ||
      !samePart(naming.regionsAlways, defaults.regionsAlways));
  return (
    <SettingsSection
      id="language-in-names"
      title="Language in names"
      disabled={disabled}
      onReset={
        changed
          ? () =>
              onChange({
                regionsOnlyWhenNeeded: defaults.regionsOnlyWhenNeeded,
                regionsAlways: defaults.regionsAlways,
              })
          : null
      }
    >
      <SettingRow
        name="Region only when needed"
        hint="{language} leaves out the region: en-US becomes “English”. It stays when a file has the same language in another region among tracks of the same kind, like en-US and en-GB subtitles. A script such as Hant always stays."
      >
        <Switch
          checked={naming.regionsOnlyWhenNeeded}
          label="Region only when needed"
          disabled={disabled}
          onChange={(regionsOnlyWhenNeeded) => onChange({ regionsOnlyWhenNeeded })}
        />
      </SettingRow>
      <SettingRow
        name="Always show the region for"
        hint="Languages whose region stays in every name, such as pt-BR, where it matters. Each with a region."
        stacked
      >
        <ChipList
          values={naming.regionsAlways}
          label="languages that always show their region"
          placeholder="Add, e.g. pt-BR"
          emptyText="None"
          disabled={disabled}
          onChange={(regionsAlways) => onChange({ regionsAlways })}
        />
      </SettingRow>
      <div className="py-2">
        <Button
          size="sm"
          variant="ghost"
          className="h-7 px-2 text-xs"
          aria-expanded={open}
          aria-controls="language-in-names-details"
          onClick={() => setOpen(!open)}
        >
          {open ? <ChevronDown aria-hidden /> : <ChevronRight aria-hidden />}
          {open ? "Hide what is kept" : "Show what is kept"}
        </Button>
        {open && <WhatIsKept naming={naming} />}
      </div>
    </SettingsSection>
  );
}

/** The two kinds of subtag and the codes of the files in the list with their names. */
function WhatIsKept({ naming }: { naming: Naming_Serialize }) {
  const preview = useLanguageNamePreview(naming);
  return (
    <div id="language-in-names-details" className="flex flex-col gap-3 pt-2 pb-1">
      <div className="grid grid-cols-2 gap-3">
        <Group title="Always kept: script (4 letters)" examples={["Hans", "Hant", "Latn", "Cyrl"]}>
          It changes what you read, so it never goes.
        </Group>
        <Group title="Only when needed: region (2 letters or 3 digits)" examples={["US", "GB", "CH", "BR", "419"]}>
          Every region, not only these.
        </Group>
      </div>
      <h4 className="text-xs font-medium">In your files</h4>
      {preview.error ? (
        <p role="alert" className="flex items-center gap-1.5 text-xs text-destructive">
          <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
          {preview.error}
        </p>
      ) : preview.rows !== null && preview.rows.length === 0 ? (
        <p className="text-xs text-muted-foreground">
          No analysed file in the list has a language with a region or script.
        </p>
      ) : (
        <table className="w-full text-sm" aria-label="Language names in your files">
          <thead>
            <tr className="text-left text-xs text-muted-foreground">
              <th className="py-1 pr-3 font-normal">Code</th>
              <th className="py-1 pr-3 font-normal">Name</th>
              <th className="py-1 pr-3 font-normal">Why</th>
              <th className="py-1 text-right font-normal">Files</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-border">
            {(preview.rows ?? []).map((row) => (
              <tr key={row.code}>
                <td className="py-1 pr-3 font-mono text-xs">{row.code}</td>
                <td className="py-1 pr-3 select-text font-medium">{row.name}</td>
                <td className="py-1 pr-3 text-xs text-muted-foreground">{whyOf(row)}</td>
                <td className="py-1 text-right text-xs tabular-nums text-muted-foreground">{row.files}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </div>
  );
}

function Group({ title, examples, children }: { title: string; examples: string[]; children: string }) {
  return (
    <div className="flex flex-col gap-1.5 rounded-md bg-muted px-3 py-2">
      <span className="text-xs text-muted-foreground">{title}</span>
      <span className="flex flex-wrap gap-1">
        {examples.map((example) => (
          <span key={example} className="rounded-sm bg-background px-1.5 font-mono text-2xs">
            {example}
          </span>
        ))}
      </span>
      <span className="text-2xs text-muted-foreground">{children}</span>
    </div>
  );
}

/** "Region left out", with the files where it stays because another region is there. */
export function whyOf(row: LanguageNamePreview): string {
  const reason = REASONS[row.reason];
  if (row.regionKeptIn === 0) return reason;
  const files = row.regionKeptIn === 1 ? "1 file" : `${row.regionKeptIn} files`;
  return `${reason}; stays in ${files} with another region of it`;
}
