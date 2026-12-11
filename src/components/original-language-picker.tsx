import { useEffect, useId, useMemo, useState, type FormEvent } from "react";
import { Check, CircleAlert, Search } from "lucide-react";
import { commands, type LanguageName } from "@/bindings";
import { Popover, PopoverContent, PopoverTrigger } from "@/components/ui/popover";
import { unwrap, messageOf } from "@/lib/backend";
import { languageLabel, searchLanguages } from "@/lib/language-dialog";
import { cn } from "@/lib/utils";

// The language chips of the original-language dialog (D40, D48) and the title chips of Online
// subtitles: like `FilterChip` in `ui/chip.tsx`, but the language that applies now is tinted with
// a tick instead of filled.
export const CHIP =
  "inline-flex h-7 items-center gap-1.5 rounded-pill border px-2.5 text-xs outline-hidden focus-visible:ring-2 focus-visible:ring-ring";
export const CHIP_OFF = "border-border hover:bg-muted";
/** The language that applies now: tinted like a selection, with a tick. */
const CHIP_CURRENT = "border-primary/60 bg-primary/10 font-semibold text-primary";

/** A language code as a small badge, as in the track table. */
export function CodeBadge({ code }: { code: string }) {
  return (
    <span className="inline-flex min-w-6 justify-center rounded-sm bg-muted px-1 font-mono text-2xs font-semibold text-foreground uppercase">
      {code}
    </span>
  );
}

// Asked once per start; every dialog shares the answer.
let languageList: Promise<LanguageName[]> | null = null;

/** Every language with its English name (D48), for "Other language" and the names beside codes. */
export function useLanguageNames() {
  const [all, setAll] = useState<LanguageName[]>([]);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    let active = true;
    languageList ??= unwrap(commands.allLanguages, "The language names could not be read");
    languageList
      .then((list) => {
        if (active) setAll(list);
      })
      .catch((e: unknown) => {
        // Asked again by the next dialog; until then codes stand without names.
        languageList = null;
        if (active) setError(messageOf(e));
      });
    return () => {
      active = false;
    };
  }, []);
  const names = useMemo(() => new Map(all.map((l) => [l.code, l.name])), [all]);
  return { all, names, error };
}

type LanguagePillsProps = {
  /** Names the group for screen readers, e.g. "Original language of Movie.mkv". */
  label: string;
  /** The quick choices: the original languages of the profiles, in their order. */
  choices: string[];
  /** The language that applies now (ticked); `null` when none is known. */
  current: string | null;
  /** Sets a language; resolves to an error message, or `null` on success. */
  onSet: (language: string) => Promise<string | null>;
};

/**
 * Picking the original language directly (D48): one pill per language of the profiles with its
 * name, the one that applies ticked, and "Other language" for any other, by name or code. The
 * backend checks a typed code and answers with a message shown below.
 */
export function LanguagePills({ label, choices, current, onSet }: LanguagePillsProps) {
  const languages = useLanguageNames();
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const errorId = useId();
  const same = (a: string | null, b: string) => a !== null && a.toLowerCase() === b.toLowerCase();
  // A current language outside the profiles still shows, so the tick has a place.
  const shown = current !== null && !choices.some((c) => same(current, c)) ? [...choices, current] : choices;

  async function set(language: string): Promise<boolean> {
    setBusy(true);
    const message = await onSet(language);
    setBusy(false);
    setError(message);
    return message === null;
  }

  return (
    <div className="flex flex-col gap-1.5">
      <div role="group" aria-label={label} className="flex flex-wrap items-center gap-1.5">
        {shown.map((code) => {
          const on = same(current, code);
          return (
            <button
              key={code}
              type="button"
              aria-pressed={on}
              disabled={busy}
              onClick={() => void set(code)}
              className={cn(CHIP, on ? CHIP_CURRENT : CHIP_OFF)}
            >
              <CodeBadge code={code} />
              {languageLabel(languages.names, code)}
              {on && <Check className="h-3.5 w-3.5" aria-hidden />}
            </button>
          );
        })}
        <OtherLanguage
          all={languages.all}
          listError={languages.error}
          disabled={busy}
          onPick={set}
        />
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

/** "Other language": a field to type a name or code and the languages that fit, to click. */
function OtherLanguage({
  all,
  listError,
  disabled,
  onPick,
}: {
  all: LanguageName[];
  listError: string | null;
  disabled: boolean;
  onPick: (code: string) => Promise<boolean>;
}) {
  const [open, setOpen] = useState(false);
  const [text, setText] = useState("");
  const found = searchLanguages(all, text);

  async function pick(code: string) {
    if (await onPick(code)) {
      setOpen(false);
      setText("");
    }
  }

  // Enter takes the first language that fits, else the text as a code for the backend to check.
  function submit(event: FormEvent) {
    event.preventDefault();
    const typed = text.trim();
    if (typed === "") return;
    void pick(found[0]?.code ?? typed);
  }

  return (
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverTrigger asChild>
        <button type="button" disabled={disabled} className={cn(CHIP, CHIP_OFF, "text-muted-foreground")}>
          <Search className="h-3.5 w-3.5" aria-hidden />
          Other language
        </button>
      </PopoverTrigger>
      <PopoverContent align="start" className="flex w-72 flex-col gap-2 p-2">
        <form onSubmit={submit}>
          <input
            type="text"
            autoFocus
            aria-label="Language name or code"
            placeholder="Type a name or a code, e.g. Japanese or ja"
            value={text}
            onChange={(event) => setText(event.target.value)}
            className="h-8 w-full rounded-md border bg-background px-2 text-sm placeholder:text-muted-foreground focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring"
          />
        </form>
        {listError !== null ? (
          <p role="alert" className="text-xs text-destructive select-text">
            {listError} Type a code instead.
          </p>
        ) : found.length === 0 ? (
          <p className="px-1 text-xs text-muted-foreground">No language with that name. Enter takes it as a code.</p>
        ) : (
          <ul aria-label="Languages" className="flex max-h-64 flex-col overflow-y-auto">
            {found.map((language) => (
              <li key={language.code}>
                <button
                  type="button"
                  onClick={() => void pick(language.code)}
                  className="flex w-full items-center gap-2 rounded-sm px-1.5 py-1 text-left text-sm outline-hidden hover:bg-accent focus-visible:bg-accent focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring"
                >
                  <CodeBadge code={language.code} />
                  {language.name}
                </button>
              </li>
            ))}
          </ul>
        )}
      </PopoverContent>
    </Popover>
  );
}
