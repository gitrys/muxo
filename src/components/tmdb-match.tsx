import { useEffect, useState, type FormEvent } from "react";
import { CircleAlert, ImageOff, LoaderCircle, RotateCcw, Search, SearchX } from "lucide-react";
import type { LibraryFile_Serialize, TmdbOption_Serialize } from "@/bindings";
import { CopyButton } from "@/components/copy-button";
import { Button } from "@/components/ui/button";
import type { useTmdb } from "@/hooks/use-tmdb";
import { messageOf } from "@/lib/backend";
import {
  describeMatch,
  matchLanguage,
  matchTone,
  percentOf,
  posterUrl,
  tmdbOfFile,
  yearOf,
} from "@/lib/tmdb-match";
import { cn } from "@/lib/utils";

type Tmdb = ReturnType<typeof useTmdb>;

const TONE_TEXT = { good: "text-success", fair: "text-warning", poor: "text-muted-foreground" } as const;
const TONE_BAR = { good: "bg-success", fair: "bg-warning", poor: "bg-muted-foreground/50" } as const;
const FIELD =
  "h-8 rounded-md border bg-background px-2 text-sm placeholder:text-muted-foreground focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-50";

/**
 * A poster from TMDB's image server (D40), or "No image" without one or when it cannot load
 * (no network). Sent without a referrer: TMDB sees only the image path.
 */
function Poster({ path, size, className }: { path: string | null | undefined; size: "w92" | "w342"; className: string }) {
  const url = posterUrl(path, size);
  const [failed, setFailed] = useState<string | null>(null);
  if (url === null || failed === url) {
    return (
      <span
        className={cn("flex shrink-0 flex-col items-center justify-center gap-1 rounded-sm bg-muted text-muted-foreground", className)}
        aria-hidden={size === "w92"}
      >
        <ImageOff className="size-4" aria-hidden />
        {size === "w342" && <span className="text-2xs">No image</span>}
      </span>
    );
  }
  return (
    <img
      src={url}
      alt=""
      loading="lazy"
      referrerPolicy="no-referrer"
      onError={() => setFailed(url)}
      className={cn("shrink-0 rounded-sm bg-muted object-cover", className)}
    />
  );
}

/**
 * The file's TMDB match in the original-language dialog (D29, D40): what TMDB gave (for the
 * whole series of an episode), a search with posters to choose another one, "Not on TMDB" and
 * "Look up again". `onDone` closes the dialog once a choice is taken.
 */
export function TmdbSection({
  file,
  tmdb,
  onOpenSettings,
  onDone,
}: {
  file: LibraryFile_Serialize;
  tmdb: Tmdb;
  onOpenSettings: () => void;
  onDone: () => void;
}) {
  const { answer, series } = tmdbOfFile(file);
  const match = answer?.found ?? null;
  const hasKey = tmdb.status !== null && tmdb.status.state !== "none";
  const [title, setTitle] = useState("");
  const [year, setYear] = useState("");
  const [results, setResults] = useState<TmdbOption_Serialize[] | null>(null);
  const [searching, setSearching] = useState(hasKey);
  const [error, setError] = useState<string | null>(null);
  // The result the preview shows: the one under the mouse or with focus, else the first.
  const [activeKey, setActiveKey] = useState<string | null>(null);

  const act = async (action: () => Promise<unknown>) => {
    setError(null);
    try {
      await action();
      onDone();
    } catch (e: unknown) {
      setError(messageOf(e));
    }
  };

  const search = async (searchTitle: string, searchYear: number | null) => {
    setSearching(true);
    setError(null);
    try {
      setResults(await tmdb.search(searchTitle, searchYear));
      setActiveKey(null);
    } catch (e: unknown) {
      setError(messageOf(e));
    } finally {
      setSearching(false);
    }
  };

  // On opening: fill in what Muxo searched for and show its results.
  const { queryOf, search: searchTmdb } = tmdb;
  useEffect(() => {
    if (!hasKey) return;
    let active = true;
    queryOf(file.path)
      .then(async (query) => {
        if (!active) return;
        setTitle(query.title);
        setYear(query.year === null ? "" : String(query.year));
        const found = await searchTmdb(query.title, query.year);
        if (active) setResults(found);
      })
      .catch((e: unknown) => {
        if (active) setError(messageOf(e));
      })
      .finally(() => {
        if (active) setSearching(false);
      });
    return () => {
      active = false;
    };
  }, [file.path, hasKey, queryOf, searchTmdb]);

  const submit = (event: FormEvent) => {
    event.preventDefault();
    void search(title, yearOf(year));
  };

  const keyOf = (option: TmdbOption_Serialize) => `${option.type}-${option.id}`;
  const active = results?.find((option) => keyOf(option) === activeKey) ?? results?.[0] ?? null;
  const choose = (option: TmdbOption_Serialize) => void act(() => tmdb.choose(file.path, option.type, option.id));

  return (
    <section aria-labelledby="tmdb-section-title" className="flex min-h-0 flex-col gap-3">
      <div className="flex flex-wrap items-center gap-2 text-xs">
        <h3 id="tmdb-section-title" className="text-2xs font-semibold tracking-wider text-muted-foreground uppercase">
          TMDB{series !== null && <span className="tracking-normal normal-case"> for the series “{series}”</span>}
        </h3>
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
              <Button
                size="sm"
                variant="ghost"
                className="h-7 px-2 text-xs"
                title="No TMDB entry fits: the Original flag in the file decides"
                onClick={() => void act(() => tmdb.notFound(file.path))}
              >
                <SearchX aria-hidden />
                Not on TMDB
              </Button>
            </>
          ) : (
            <Button size="sm" variant="outline" className="h-7 px-2 text-xs" onClick={onOpenSettings}>
              Add a key
            </Button>
          )}
        </span>
      </div>

      {error && (
        <p role="alert" className="flex items-center gap-1.5 text-xs text-destructive">
          <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
          <span className="min-w-0 flex-1 select-text">{error}</span>
          <CopyButton text={error} />
        </p>
      )}

      {hasKey && (
        <>
          <form onSubmit={submit} className="flex items-center gap-2">
            <input
              type="text"
              aria-label="Title to search on TMDB"
              placeholder="Title"
              className={cn(FIELD, "min-w-0 flex-1")}
              value={title}
              onChange={(event) => setTitle(event.target.value)}
            />
            <input
              type="text"
              inputMode="numeric"
              maxLength={4}
              aria-label="Year (optional)"
              placeholder="Year"
              className={cn(FIELD, "w-20 tabular-nums")}
              value={year}
              onChange={(event) => setYear(event.target.value.replace(/\D/g, ""))}
            />
            <Button type="submit" size="sm" disabled={searching || title.trim() === ""}>
              <Search aria-hidden />
              Search
            </Button>
          </form>

          <div className="flex min-h-0 gap-4">
            <div className="min-h-0 min-w-0 flex-1">
              {searching ? (
                <p className="flex items-center gap-2 text-xs text-muted-foreground" aria-live="polite">
                  <LoaderCircle className="h-3.5 w-3.5 animate-spin text-primary" aria-hidden />
                  Searching TMDB…
                </p>
              ) : results !== null && results.length === 0 ? (
                <p className="text-xs text-muted-foreground">Nothing found. Try another spelling or without the year.</p>
              ) : (
                results !== null && (
                  <ul aria-label="TMDB results" className="flex max-h-[22rem] flex-col gap-0.5 overflow-y-auto pr-1">
                    {results.map((option) => {
                      const tone = matchTone(option.similarity);
                      const percent = percentOf(option.similarity);
                      const key = keyOf(option);
                      return (
                        <li key={key}>
                          <button
                            type="button"
                            onClick={() => choose(option)}
                            onMouseEnter={() => setActiveKey(key)}
                            onFocus={() => setActiveKey(key)}
                            title="Use this match"
                            className={cn(
                              "flex w-full items-center gap-3 rounded-md px-2 py-1 text-left text-xs outline-hidden hover:bg-accent focus-visible:ring-[3px] focus-visible:ring-ring/50",
                              active !== null && keyOf(active) === key && "bg-accent/60",
                            )}
                          >
                            <Poster path={option.poster} size="w92" className="h-12 w-8" />
                            <span className="min-w-0 flex-1 truncate font-medium">{describeMatch(option)}</span>
                            <span className="w-20 shrink-0 text-muted-foreground">{matchLanguage(option)}</span>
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

            {/* The preview needs room; in a narrow window the list alone remains. */}
            <aside aria-label="Preview" className="hidden w-56 shrink-0 flex-col gap-2 border-l pl-4 lg:flex">
              {active ? (
                <>
                  <Poster key={keyOf(active)} path={active.poster} size="w342" className="aspect-[2/3] w-full" />
                  <p className="text-sm font-semibold">{describeMatch(active)}</p>
                  <p className="text-xs text-muted-foreground">Original language {matchLanguage(active)}</p>
                  <Button size="sm" onClick={() => choose(active)}>
                    Use
                  </Button>
                  <p className="text-center text-2xs text-muted-foreground">Or click a row: it is used right away.</p>
                </>
              ) : (
                <p className="m-auto text-center text-xs text-muted-foreground">
                  The poster of the highlighted result shows here.
                </p>
              )}
            </aside>
          </div>
        </>
      )}
    </section>
  );
}
