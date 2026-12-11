import { ArrowRight, CircleAlert } from "lucide-react";
import {
  EPISODE_PLACEHOLDERS,
  FILM_PLACEHOLDERS,
  TITLE_LANGUAGES,
  type FileNaming_Serialize,
  type TitleSource,
  type WithoutMatch,
} from "@/bindings";
import { useAutoSave, useDraft } from "@/hooks/use-auto-save";
import { useFileNamePreview, useFileNaming } from "@/hooks/use-file-naming";
import { cn } from "@/lib/utils";
import { FIELD, SaveLine, SegmentedControl, SettingRow, SettingsSection, TemplateField } from "./settings-form";

type Naming = FileNaming_Serialize;

/** How many examples the preview shows (`output_name::preview_sources`). */
const PREVIEW_EXAMPLES = 3;

const RENAME_CHOICES: { value: "template" | "keep"; label: string }[] = [
  { value: "template", label: "Template" },
  { value: "keep", label: "Keep source name" },
];

const ZERO_CHOICES: { value: "zero" | "plain"; label: string }[] = [
  { value: "zero", label: "S01E03" },
  { value: "plain", label: "S1E3" },
];

const TITLE_FROM_CHOICES: { value: TitleSource; label: string }[] = [
  { value: "tmdb", label: "TMDB" },
  { value: "fileName", label: "File name" },
];

const WITHOUT_MATCH_CHOICES: { value: WithoutMatch; label: string }[] = [
  { value: "fileName", label: "Title from file name" },
  { value: "keep", label: "Keep source name" },
];

/**
 * How remuxed files are named (D127): templates for films and episodes, where the title comes
 * from, with a preview of example files. Saved by itself after a pause, with Undo (W8, D207), so
 * the backend checks the templates once, not on each key press; not while the preview shows the
 * template is wrong.
 */
export function FileNamesSettings() {
  const naming = useFileNaming();
  const { saved, defaults, busy } = naming;
  const draft = useDraft<Naming>();
  const preview = useFileNamePreview(draft[0] ?? saved);
  const auto = useAutoSave({ saved, save: naming.save, ready: preview.error === null, what: "File names", draft });
  const { shown } = auto;

  if (shown === null) {
    return naming.error ? <ErrorLine message={naming.error} /> : null;
  }
  const set = (part: Partial<Naming>) => auto.set({ ...shown, ...part });
  const resetOf = <K extends keyof Naming>(key: K) =>
    defaults !== null && shown[key] !== defaults[key] ? () => set({ [key]: defaults[key] }) : null;
  const off = !shown.rename;
  const fromFile = shown.titleFrom === "fileName";

  return (
    <div className="flex flex-col gap-6">
      <SettingsSection title="Preview">
        <p className="py-3 text-xs text-muted-foreground">
          The names three example files would get, also before saving. A remux writes the file under this name in
          the output folder.
        </p>
        {/* While a template is not right (as it is mid-typing) the last names stay, dimmed, and the
            message has a line of its own that is always there: nothing below moves. Before the
            first answer the rows keep their place empty. */}
        <ul
          role="status"
          aria-label="File name preview"
          className={cn("flex flex-col gap-2 transition-opacity", preview.error !== null && "opacity-40")}
        >
          {preview.rows === null
            ? Array.from({ length: PREVIEW_EXAMPLES }, (_, i) => (
                <li key={i} className="flex flex-col gap-0.5" aria-hidden>
                  <span className="text-xs">&nbsp;</span>
                  <span className="text-sm">&nbsp;</span>
                </li>
              ))
            : preview.rows.map((row) => (
                <li key={row.source} className="flex flex-col gap-0.5">
                  <span className="truncate text-xs text-muted-foreground" title={row.source}>
                    {row.source}
                  </span>
                  <span className="flex min-w-0 items-center gap-2 text-sm">
                    <ArrowRight className="h-3.5 w-3.5 shrink-0 text-muted-foreground" aria-hidden />
                    <span className={cn("select-text truncate", row.name.renamed ? "font-medium" : "text-muted-foreground")}>
                      {row.name.stem}.mkv
                    </span>
                    {!row.name.renamed && <span className="shrink-0 text-xs text-muted-foreground italic">kept</span>}
                  </span>
                </li>
              ))}
        </ul>
        <div className="flex h-9 items-center">
          {preview.error !== null && <ErrorLine message={preview.error} oneLine />}
        </div>
      </SettingsSection>

      <SettingsSection title="Name">
        <SettingRow
          name="Remuxed files"
          hint="Template: named by the templates below. Keep source name: as before, the name of the source file."
          disabled={busy}
          onReset={resetOf("rename")}
        >
          <SegmentedControl
            label="Remuxed files"
            value={shown.rename ? "template" : "keep"}
            options={RENAME_CHOICES}
            disabled={busy}
            onChange={(value) => set({ rename: value === "template" })}
          />
        </SettingRow>
        <SettingRow
          name="Films"
          hint="Placeholders: click one to put it in at the cursor."
          stacked
          disabled={busy || off}
          onReset={resetOf("films")}
        >
          <TemplateField
            label="Film template"
            className="w-full max-w-xl"
            maxLength={200}
            value={shown.films}
            placeholders={FILM_PLACEHOLDERS}
            disabled={busy || off}
            onChange={(films) => set({ films })}
          />
        </SettingRow>
        <SettingRow
          name="Episodes"
          hint="A double episode gets both numbers: S01E01-E02."
          stacked
          disabled={busy || off}
          onReset={resetOf("episodes")}
        >
          <TemplateField
            label="Episode template"
            className="w-full max-w-xl"
            maxLength={200}
            value={shown.episodes}
            placeholders={EPISODE_PLACEHOLDERS}
            disabled={busy || off}
            onChange={(episodes) => set({ episodes })}
          />
        </SettingRow>
        <SettingRow
          name="Season and episode"
          hint="With a leading zero below 10, or without. From 10 on the number stays as it is."
          disabled={busy || off}
          onReset={resetOf("leadingZero")}
        >
          <SegmentedControl
            label="Season and episode"
            value={shown.leadingZero ? "zero" : "plain"}
            options={ZERO_CHOICES}
            disabled={busy || off}
            onChange={(value) => set({ leadingZero: value === "zero" })}
          />
        </SettingRow>
      </SettingsSection>

      <SettingsSection title="Title">
        <SettingRow
          name="Title from"
          hint="TMDB: the match found for the original language. File name: title and year as read from the file name."
          disabled={busy || off}
          onReset={resetOf("titleFrom")}
        >
          <SegmentedControl
            label="Title from"
            value={shown.titleFrom}
            options={TITLE_FROM_CHOICES}
            disabled={busy || off}
            onChange={(titleFrom) => set({ titleFrom })}
          />
        </SettingRow>
        <SettingRow
          name="Title language"
          hint="The title as TMDB gives it in this language. Muxo asks TMDB once per film or series and keeps the answer."
          disabled={busy || off || fromFile}
          onReset={resetOf("titleLanguage")}
        >
          <select
            aria-label="Title language"
            className={cn(FIELD, "w-48")}
            disabled={busy || off || fromFile}
            value={shown.titleLanguage}
            onChange={(event) => set({ titleLanguage: event.target.value })}
          >
            {TITLE_LANGUAGES.map((language) => (
              <option key={language.code} value={language.code}>
                {language.name}
              </option>
            ))}
          </select>
        </SettingRow>
        <SettingRow
          name="Without a TMDB match"
          hint="When TMDB found nothing, the match is uncertain, or the title is not looked up yet."
          disabled={busy || off || fromFile}
          onReset={resetOf("withoutMatch")}
        >
          <SegmentedControl
            label="Without a TMDB match"
            value={shown.withoutMatch}
            options={WITHOUT_MATCH_CHOICES}
            disabled={busy || off || fromFile}
            onChange={(withoutMatch) => set({ withoutMatch })}
          />
        </SettingRow>
      </SettingsSection>

      <SettingsSection title="Always">
        <ul className="flex list-disc flex-col gap-1 py-3 pl-4 text-xs text-muted-foreground">
          <li>A name that is taken in the output folder gets “ (2)”, “ (3)” and so on: Muxo never overwrites a file.</li>
          <li>Characters Windows does not allow in names are left out; “:” becomes “ - ”.</li>
          <li>Empty brackets and spaces at the ends go, e.g. “()” when a film has no year.</li>
          <li>A name that would be empty or not allowed keeps the source name.</li>
        </ul>
      </SettingsSection>

      <SaveLine busy={busy} changed={auto.changed} error={naming.error} onDiscard={auto.discard} />
    </div>
  );
}

/** A message in red; `oneLine` keeps it to one line (cut, whole in the tooltip) for a fixed place. */
function ErrorLine({ message, oneLine = false }: { message: string; oneLine?: boolean }) {
  return (
    <p
      role="alert"
      className="flex min-w-0 items-center gap-1.5 text-xs text-destructive"
      title={oneLine ? message : undefined}
    >
      <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
      <span className={cn(oneLine && "truncate")}>{message}</span>
    </p>
  );
}
