import { useId, useState, type FormEvent } from "react";
import { CircleAlert } from "lucide-react";
import type { LibraryFile_Serialize } from "@/bindings";
import { Button } from "@/components/ui/button";
import { choicesForFile } from "@/lib/original-language";
import { cn } from "@/lib/utils";

const CHIP =
  "inline-flex h-7 items-center gap-1.5 rounded-pill border px-2.5 text-xs outline-hidden focus-visible:ring-[3px] focus-visible:ring-ring/50";
const CHIP_ON = "border-foreground bg-foreground font-semibold text-background";
const CHIP_OFF = "border-border hover:bg-muted";

type FileOriginalLanguageProps = {
  file: LibraryFile_Serialize;
  onSetFile: (paths: string[], language: string | null) => Promise<string | null>;
  onSetSeries: (seriesKey: string, language: string | null) => Promise<string | null>;
};

/** Original language of one file, or of its whole series when it is an episode. */
export function FileOriginalLanguage({ file, onSetFile, onSetSeries }: FileOriginalLanguageProps) {
  const series = file.series;
  // Starts where the value that applies is set: the series, unless the file has its own.
  const [scope, setScope] = useState<"file" | "series">(
    series && file.originalLanguage === null && file.seriesLanguage !== null ? "series" : "file",
  );
  const forSeries = series !== null && scope === "series";

  return (
    <div className="flex flex-col gap-2 border-b px-4 py-2">
      <div className="flex flex-wrap items-center gap-2">
        <span className="text-2xs font-semibold uppercase tracking-wider text-muted-foreground">
          Original language
        </span>
        {series && (
          <div role="group" aria-label="Set the original language for" className="flex gap-1">
            <button
              type="button"
              aria-pressed={!forSeries}
              onClick={() => setScope("file")}
              className={cn(CHIP, !forSeries ? CHIP_ON : CHIP_OFF)}
            >
              This file
            </button>
            <button
              type="button"
              aria-pressed={forSeries}
              onClick={() => setScope("series")}
              className={cn(CHIP, forSeries ? CHIP_ON : CHIP_OFF)}
            >
              Whole series “{series.name}”
            </button>
          </div>
        )}
      </div>
      <OriginalLanguagePicker
        label={forSeries ? `Original language of the series ${series.name}` : `Original language of ${file.name}`}
        choices={choicesForFile(file)}
        current={forSeries ? file.seriesLanguage : file.originalLanguage}
        onSet={(language) => (forSeries ? onSetSeries(series.key, language) : onSetFile([file.path], language))}
      />
      {forSeries && file.originalLanguage !== null && (
        <p className="text-xs text-muted-foreground">
          This file has its own setting ({file.originalLanguage}), which wins over the series.
        </p>
      )}
    </div>
  );
}

type OriginalLanguagePickerProps = {
  /** Names the group for screen readers, e.g. "Original language of Movie.mkv". */
  label: string;
  /** Quick choices as language codes. */
  choices: string[];
  /** The value set by hand; `null` for automatic, `undefined` when several files differ. */
  current: string | null | undefined;
  /** Sets a language (`null`: automatic); resolves to an error message, or `null` on success. */
  onSet: (language: string | null) => Promise<string | null>;
};

/**
 * Original language by hand: "Automatic", one chip per likely language, and a field for any
 * other code. The backend checks the code and answers with a message the field shows.
 */
export function OriginalLanguagePicker({ label, choices, current, onSet }: OriginalLanguagePickerProps) {
  const [other, setOther] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const errorId = useId();
  const shown =
    current && !choices.some((c) => c.toLowerCase() === current.toLowerCase()) ? [...choices, current] : choices;

  async function set(language: string | null) {
    setBusy(true);
    const message = await onSet(language);
    setBusy(false);
    setError(message);
    return message === null;
  }

  async function submitOther(event: FormEvent) {
    event.preventDefault();
    if (other.trim() === "") return;
    if (await set(other)) setOther("");
  }

  return (
    <div className="flex flex-col gap-1.5">
      <div role="group" aria-label={label} className="flex flex-wrap items-center gap-1.5">
        <button
          type="button"
          aria-pressed={current === null}
          disabled={busy}
          onClick={() => void set(null)}
          className={cn(CHIP, current === null ? CHIP_ON : CHIP_OFF)}
        >
          Automatic
        </button>
        {shown.map((code) => {
          const on = current?.toLowerCase() === code.toLowerCase();
          return (
            <button
              key={code}
              type="button"
              aria-pressed={on}
              disabled={busy}
              onClick={() => void set(code)}
              className={cn(CHIP, "font-mono uppercase", on ? CHIP_ON : CHIP_OFF)}
            >
              {code}
            </button>
          );
        })}
        <form onSubmit={(event) => void submitOther(event)} className="flex items-center gap-1">
          <label>
            <span className="sr-only">Other language code</span>
            <input
              type="text"
              value={other}
              onChange={(event) => {
                setOther(event.target.value);
                setError(null);
              }}
              placeholder="Other, e.g. ja"
              aria-invalid={error !== null}
              aria-describedby={error ? errorId : undefined}
              className="h-7 w-32 rounded-md border bg-background px-2 text-xs placeholder:text-muted-foreground focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring aria-[invalid=true]:border-destructive"
            />
          </label>
          <Button type="submit" size="sm" variant="outline" className="h-7 px-2 text-xs" disabled={busy}>
            Set
          </Button>
        </form>
      </div>
      {error && (
        <p id={errorId} role="alert" className="flex items-center gap-1.5 text-xs text-destructive">
          <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
          {error}
        </p>
      )}
    </div>
  );
}
