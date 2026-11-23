import { useId, useState, type FormEvent } from "react";
import { CircleAlert } from "lucide-react";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

// The toggle chips of the style guide, also used by the original-language dialog (D40).
export const CHIP =
  "inline-flex h-7 items-center gap-1.5 rounded-pill border px-2.5 text-xs outline-hidden focus-visible:ring-[3px] focus-visible:ring-ring/50";
export const CHIP_ON = "border-foreground bg-foreground font-semibold text-background";
export const CHIP_OFF = "border-border hover:bg-muted";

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
