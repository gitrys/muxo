import { useEffect, useState, type FormEvent, type KeyboardEvent } from "react";
import { CircleAlert, LoaderCircle, RotateCcw, Search, SearchX, X } from "lucide-react";
import type { LibraryFile_Serialize, TmdbOption_Serialize } from "@/bindings";
import { Button } from "@/components/ui/button";
import type { useTmdb } from "@/hooks/use-tmdb";
import { describeMatch, matchLanguage, matchTone, percentOf, tmdbOfFile, yearOf } from "@/lib/tmdb-match";
import { cn } from "@/lib/utils";

type Tmdb = ReturnType<typeof useTmdb>;

const TONE_TEXT = { good: "text-success", fair: "text-warning", poor: "text-muted-foreground" } as const;
const TONE_BAR = { good: "bg-success", fair: "bg-warning", poor: "bg-muted-foreground/50" } as const;
const FIELD =
  "h-7 rounded-md border bg-background px-2 text-xs placeholder:text-muted-foreground focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-50";

const messageOf = (e: unknown) => (e instanceof Error ? e.message : String(e));

/**
 * The file's TMDB match in the details (D29, 6b): what TMDB gave (for the whole series of an
 * episode), and a search to choose another one, mark it "not on TMDB" or look it up again.
 */
export function TmdbMatchRow({
  file,
  tmdb,
  onOpenSettings,
}: {
  file: LibraryFile_Serialize;
  tmdb: Tmdb;
  onOpenSettings: () => void;
}) {
  const { answer, series } = tmdbOfFile(file);
  const hasKey = tmdb.status !== null && tmdb.status.state !== "none";
  const [open, setOpen] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const match = answer?.found ?? null;

  const act = async (action: () => Promise<unknown>) => {
    setError(null);
    try {
      await action();
      setOpen(false);
    } catch (e: unknown) {
      setError(messageOf(e));
    }
  };

  return (
    <div className="flex flex-col gap-2 border-b px-4 py-2">
      <div className="flex flex-wrap items-center gap-2 text-xs">
        <span className="text-2xs font-semibold uppercase tracking-wider text-muted-foreground">
          TMDB{series !== null && <span className="normal-case tracking-normal"> for the series “{series}”</span>}
        </span>
        {answer === null ? (
          <span className="text-muted-foreground">{hasKey ? "Not looked up yet" : "No TMDB key"}</span>
        ) : match === null ? (
          <span className="text-muted-foreground">Not on TMDB</span>
        ) : (
          <span className="flex flex-wrap items-center gap-1.5">
            <span className="font-medium select-text">{describeMatch(match)}</span>
            <span className="text-muted-foreground">· {matchLanguage(match)}</span>
            {match.uncertain && !answer.byHand && <span className="text-warning">· uncertain match</span>}
          </span>
        )}
        {answer?.byHand && <span className="text-muted-foreground">· chosen by you</span>}
        <span className="ml-auto flex items-center gap-1">
          {hasKey ? (
            <>
              <Button
                size="sm"
                variant="ghost"
                className="h-7 px-2 text-xs"
                aria-expanded={open}
                onClick={() => setOpen((shown) => !shown)}
              >
                <Search aria-hidden />
                {match === null ? "Search…" : "Change…"}
              </Button>
              {answer !== null && (
                <Button
                  size="sm"
                  variant="ghost"
                  className="h-7 px-2 text-xs"
                  title="Drop this answer and let Muxo look it up again"
                  onClick={() => void act(() => tmdb.lookUpAgain(file.path))}
                >
                  <RotateCcw aria-hidden />
                  Look up again
                </Button>
              )}
            </>
          ) : (
            <Button size="sm" variant="ghost" className="h-7 px-2 text-xs" onClick={onOpenSettings}>
              Add a key
            </Button>
          )}
        </span>
      </div>
      {error && !open && (
        <p role="alert" className="flex items-center gap-1.5 text-xs text-destructive">
          <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
          {error}
        </p>
      )}
      {open && (
        <TmdbSearch
          // A new file starts a new search.
          key={file.path}
          path={file.path}
          tmdb={tmdb}
          onClose={() => setOpen(false)}
          onChoose={(option) => void act(() => tmdb.choose(file.path, option.type, option.id))}
          onNotFound={() => void act(() => tmdb.notFound(file.path))}
          error={error}
        />
      )}
    </div>
  );
}

function TmdbSearch({
  path,
  tmdb,
  onClose,
  onChoose,
  onNotFound,
  error,
}: {
  path: string;
  tmdb: Tmdb;
  onClose: () => void;
  onChoose: (option: TmdbOption_Serialize) => void;
  onNotFound: () => void;
  error: string | null;
}) {
  const [title, setTitle] = useState("");
  const [year, setYear] = useState("");
  const [results, setResults] = useState<TmdbOption_Serialize[] | null>(null);
  const [searching, setSearching] = useState(true);
  const [searchError, setSearchError] = useState<string | null>(null);

  const search = async (searchTitle: string, searchYear: number | null) => {
    setSearching(true);
    setSearchError(null);
    try {
      setResults(await tmdb.search(searchTitle, searchYear));
    } catch (e: unknown) {
      setSearchError(messageOf(e));
    } finally {
      setSearching(false);
    }
  };

  // On opening: fill in what Muxo searched for and show its results.
  const { queryOf, search: searchTmdb } = tmdb;
  useEffect(() => {
    let active = true;
    queryOf(path)
      .then(async (query) => {
        if (!active) return;
        setTitle(query.title);
        setYear(query.year === null ? "" : String(query.year));
        const found = await searchTmdb(query.title, query.year);
        if (active) setResults(found);
      })
      .catch((e: unknown) => {
        if (active) setSearchError(messageOf(e));
      })
      .finally(() => {
        if (active) setSearching(false);
      });
    return () => {
      active = false;
    };
  }, [path, queryOf, searchTmdb]);

  const submit = (event: FormEvent) => {
    event.preventDefault();
    void search(title, yearOf(year));
  };

  const escape = (event: KeyboardEvent) => {
    if (event.key === "Escape") {
      event.preventDefault();
      onClose();
    }
  };

  const shownError = searchError ?? error;
  return (
    <div className="flex flex-col gap-2 rounded-md bg-muted/40 p-2" onKeyDown={escape}>
      <form onSubmit={submit} className="flex flex-wrap items-center gap-2">
        <input
          type="text"
          aria-label="Title to search on TMDB"
          placeholder="Title"
          className={cn(FIELD, "w-64")}
          value={title}
          onChange={(event) => setTitle(event.target.value)}
        />
        <input
          type="text"
          inputMode="numeric"
          maxLength={4}
          aria-label="Year (optional)"
          placeholder="Year"
          className={cn(FIELD, "w-16 tabular-nums")}
          value={year}
          onChange={(event) => setYear(event.target.value.replace(/\D/g, ""))}
        />
        <Button type="submit" size="sm" className="h-7 px-2 text-xs" disabled={searching || title.trim() === ""}>
          <Search aria-hidden />
          Search
        </Button>
        <Button
          type="button"
          size="sm"
          variant="ghost"
          className="h-7 px-2 text-xs"
          title="No TMDB entry fits: the Original flag in the file decides"
          onClick={onNotFound}
        >
          <SearchX aria-hidden />
          Not on TMDB
        </Button>
        <Button type="button" size="sm" variant="ghost" className="ml-auto h-7 px-2 text-xs" onClick={onClose}>
          <X aria-hidden />
          Cancel
        </Button>
      </form>
      {shownError && (
        <p role="alert" className="flex items-center gap-1.5 text-xs text-destructive">
          <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
          {shownError}
        </p>
      )}
      {searching ? (
        <p className="flex items-center gap-2 text-xs text-muted-foreground" aria-live="polite">
          <LoaderCircle className="h-3.5 w-3.5 animate-spin text-primary" aria-hidden />
          Searching TMDB…
        </p>
      ) : results !== null && results.length === 0 ? (
        <p className="text-xs text-muted-foreground">Nothing found. Try another spelling or without the year.</p>
      ) : (
        results !== null && (
          <ul aria-label="TMDB results" className="flex max-h-72 flex-col gap-0.5 overflow-y-auto">
            {results.map((option) => {
              const tone = matchTone(option.similarity);
              const percent = percentOf(option.similarity);
              return (
                <li key={`${option.type}-${option.id}`}>
                  <button
                    type="button"
                    onClick={() => onChoose(option)}
                    className="flex w-full items-center gap-3 rounded-md px-2 py-1 text-left text-xs outline-hidden hover:bg-accent focus-visible:ring-[3px] focus-visible:ring-ring/50"
                  >
                    <span className="min-w-0 flex-1 truncate font-medium">{describeMatch(option)}</span>
                    <span className="w-24 shrink-0 text-muted-foreground">{matchLanguage(option)}</span>
                    <span className={cn("flex w-24 shrink-0 items-center gap-1.5 tabular-nums", TONE_TEXT[tone])}>
                      <span className="h-1.5 w-12 overflow-hidden rounded-pill bg-muted" aria-hidden>
                        <span className={cn("block h-full", TONE_BAR[tone])} style={{ width: `${percent}%` }} />
                      </span>
                      {percent} %<span className="sr-only"> match</span>
                    </span>
                  </button>
                </li>
              );
            })}
          </ul>
        )
      )}
    </div>
  );
}
