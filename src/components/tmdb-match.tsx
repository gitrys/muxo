import { useEffect, useState, type FormEvent } from "react";
import { CircleAlert, ImageOff, LoaderCircle, RotateCcw, Search, SearchX } from "lucide-react";
import type { LibraryFile_Serialize, TmdbOption_Serialize } from "@/bindings";
import { CHIP, CHIP_OFF, CHIP_ON, CodeBadge } from "@/components/original-language-picker";
import { CopyButton } from "@/components/copy-button";
import { Button } from "@/components/ui/button";
import type { useTmdb } from "@/hooks/use-tmdb";
import { messageOf } from "@/lib/backend";
import { languageLabel, resultCounts, shownResults, type ResultFilter, type ResultSort } from "@/lib/language-dialog";
import {
  describeMatch,
  matchTone,
  percentOf,
  posterUrl,
  tmdbOfFile,
  typeLabel,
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

/** The search, its results and the choice of a TMDB match for one file (D29, D40, D48). */
export function useTmdbSearch(file: LibraryFile_Serialize, tmdb: Tmdb, onDone: () => void) {
  const { answer, series } = tmdbOfFile(file);
  const hasKey = tmdb.status !== null && tmdb.status.state !== "none";
  const [title, setTitle] = useState("");
  const [year, setYear] = useState("");
  const [results, setResults] = useState<TmdbOption_Serialize[] | null>(null);
  const [searching, setSearching] = useState(hasKey);
  const [error, setError] = useState<string | null>(null);
  // The result the preview shows: the one under the mouse or with focus, else the first shown.
  const [activeKey, setActiveKey] = useState<string | null>(null);
  const [filter, setFilter] = useState<ResultFilter>("all");
  const [sort, setSort] = useState<ResultSort>("match");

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

  const shown = results === null ? null : shownResults(results, filter, sort);
  const active = shown?.find((option) => keyOf(option) === activeKey) ?? shown?.[0] ?? null;

  return {
    answer,
    series,
    hasKey,
    title,
    setTitle,
    year,
    setYear,
    results,
    shown,
    counts: resultCounts(results ?? []),
    filter,
    setFilter,
    sort,
    setSort,
    searching,
    error,
    active,
    setActiveKey,
    submit: (event: FormEvent) => {
      event.preventDefault();
      void search(title, yearOf(year));
    },
    choose: (option: TmdbOption_Serialize) => void act(() => tmdb.choose(file.path, option.type, option.id)),
    lookUpAgain: () => void act(() => tmdb.lookUpAgain(file.path)),
    notFound: () => void act(() => tmdb.notFound(file.path)),
  };
}

export type TmdbSearch = ReturnType<typeof useTmdbSearch>;

function keyOf(option: TmdbOption_Serialize): string {
  return `${option.type}-${option.id}`;
}

const FILTERS: { id: ResultFilter; label: string }[] = [
  { id: "all", label: "All" },
  { id: "movie", label: "Movies" },
  { id: "tv", label: "Series" },
];

const SORTS: { id: ResultSort; label: string }[] = [
  { id: "match", label: "Best match" },
  { id: "year", label: "Newest" },
  { id: "title", label: "Title" },
];

/** Title, year, type, language, match: the columns of the result table and its head. */
const RESULT_COLUMNS = "grid grid-cols-[2rem_minmax(0,1fr)_3rem_4.5rem_8.5rem_7.5rem] items-center gap-3 px-2";

/**
 * The TMDB part of the original-language dialog (D48): the search, the results as a table to
 * filter and sort (a click on a row takes it), and below it what TMDB gave with "Look up again"
 * and "Not on TMDB". Without a key only "Add a key".
 */
export function TmdbResults({
  search,
  names,
  onOpenSettings,
}: {
  search: TmdbSearch;
  names: ReadonlyMap<string, string>;
  onOpenSettings: () => void;
}) {
  const { answer, hasKey } = search;
  const match = answer?.found ?? null;

  if (!hasKey) {
    return (
      <div className="flex flex-1 flex-col items-center justify-center gap-2 rounded-md border border-dashed p-6 text-center text-sm text-muted-foreground">
        Muxo finds the original language on TMDB with your own free API key.
        <Button size="sm" variant="outline" onClick={onOpenSettings}>
          Add a key
        </Button>
      </div>
    );
  }

  return (
    <div className="flex min-h-0 flex-1 flex-col gap-2">
      <form onSubmit={search.submit} className="flex items-center gap-2">
        <span className="relative min-w-0 flex-1">
          <Search className="absolute top-1/2 left-2 size-4 -translate-y-1/2 text-muted-foreground" aria-hidden />
          <input
            type="text"
            aria-label="Title to search on TMDB"
            placeholder="Title"
            className={cn(FIELD, "w-full pl-8")}
            value={search.title}
            onChange={(event) => search.setTitle(event.target.value)}
          />
        </span>
        <input
          type="text"
          inputMode="numeric"
          maxLength={4}
          aria-label="Year (optional)"
          placeholder="Year"
          className={cn(FIELD, "w-20 tabular-nums")}
          value={search.year}
          onChange={(event) => search.setYear(event.target.value.replace(/\D/g, ""))}
        />
        <Button type="submit" size="sm" disabled={search.searching || search.title.trim() === ""}>
          Search
        </Button>
      </form>

      <div className="flex items-center gap-1.5">
        <div role="group" aria-label="Show" className="flex gap-1">
          {FILTERS.map(({ id, label }) => (
            <button
              key={id}
              type="button"
              aria-pressed={search.filter === id}
              onClick={() => search.setFilter(id)}
              className={cn(CHIP, search.filter === id ? CHIP_ON : CHIP_OFF)}
            >
              {label}
              <span className="tabular-nums opacity-70">{search.counts[id]}</span>
            </button>
          ))}
        </div>
        <label className="ml-auto flex items-center gap-1.5 text-xs text-muted-foreground">
          Sort
          <select
            value={search.sort}
            onChange={(event) => search.setSort(event.target.value as ResultSort)}
            className={cn(FIELD, "h-7 text-xs text-foreground")}
          >
            {SORTS.map(({ id, label }) => (
              <option key={id} value={id}>
                {label}
              </option>
            ))}
          </select>
        </label>
      </div>

      <div className="flex min-h-0 flex-1 flex-col overflow-hidden rounded-md border">
        <div
          aria-hidden
          className={cn(
            RESULT_COLUMNS,
            "h-8 shrink-0 border-b bg-muted/40 text-2xs font-semibold tracking-wider text-muted-foreground uppercase",
          )}
        >
          <span />
          <span>Title</span>
          <span>Year</span>
          <span>Type</span>
          <span>Language</span>
          <span>Match</span>
        </div>
        <div className="min-h-0 flex-1 overflow-y-auto">
          {search.searching ? (
            <p className="flex items-center gap-2 p-3 text-xs text-muted-foreground" aria-live="polite">
              <LoaderCircle className="h-3.5 w-3.5 animate-spin text-primary" aria-hidden />
              Searching TMDB…
            </p>
          ) : search.shown !== null && search.shown.length === 0 ? (
            <p className="p-3 text-xs text-muted-foreground">
              {search.results?.length ? "None of this type." : "Nothing found. Try another spelling or without the year."}
            </p>
          ) : (
            search.shown !== null && (
              <ul aria-label="TMDB results">
                {search.shown.map((option) => (
                  <ResultRow
                    key={keyOf(option)}
                    option={option}
                    names={names}
                    highlighted={search.active !== null && keyOf(search.active) === keyOf(option)}
                    onShow={() => search.setActiveKey(keyOf(option))}
                    onChoose={() => search.choose(option)}
                  />
                ))}
              </ul>
            )
          )}
        </div>
      </div>

      <div className="flex flex-wrap items-center gap-x-2 gap-y-1 text-xs text-muted-foreground">
        <span className="min-w-0 truncate select-text">
          TMDB{search.series !== null && ` for the series “${search.series}”`}:{" "}
          {answer === null ? (
            "not looked up yet"
          ) : match === null ? (
            "not on TMDB"
          ) : (
            <>
              <span className="font-medium text-foreground">{describeMatch(match)}</span>
              {match.uncertain && !answer.byHand && <span className="text-warning"> · uncertain match</span>}
            </>
          )}
          {answer?.byHand && " · chosen by you"}
        </span>
        <span className="ml-auto flex items-center gap-1">
          {answer !== null && (
            <Button
              size="sm"
              variant="ghost"
              className="h-7 px-2 text-xs"
              title="Drop this answer and let Muxo look it up again"
              onClick={search.lookUpAgain}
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
            onClick={search.notFound}
          >
            <SearchX aria-hidden />
            Not on TMDB
          </Button>
        </span>
      </div>

      {search.error && (
        <p role="alert" className="flex items-center gap-1.5 text-xs text-destructive">
          <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
          <span className="min-w-0 flex-1 select-text">{search.error}</span>
          <CopyButton text={search.error} />
        </p>
      )}
    </div>
  );
}

/** One result: a button over the whole row, which takes the match. */
function ResultRow({
  option,
  names,
  highlighted,
  onShow,
  onChoose,
}: {
  option: TmdbOption_Serialize;
  names: ReadonlyMap<string, string>;
  highlighted: boolean;
  onShow: () => void;
  onChoose: () => void;
}) {
  const tone = matchTone(option.similarity);
  const percent = percentOf(option.similarity);
  const language = languageLabel(names, option.originalLanguage);
  return (
    <li>
      <button
        type="button"
        onClick={onChoose}
        onMouseEnter={onShow}
        onFocus={onShow}
        title="Use this match"
        aria-label={`Use ${describeMatch(option)}, ${language}, ${percent} % match`}
        className={cn(
          RESULT_COLUMNS,
          "w-full border-b py-1.5 text-left text-sm outline-hidden hover:bg-accent focus-visible:bg-accent focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring",
          highlighted &&
            "relative bg-primary/10 before:absolute before:inset-y-0 before:left-0 before:w-0.5 before:bg-primary before:content-['']",
        )}
      >
        <Poster path={option.poster} size="w92" className="h-12 w-8" />
        <span className="min-w-0">
          <span className="block truncate font-medium">{option.title}</span>
          <span className="block font-mono text-2xs text-muted-foreground">TMDB {option.id}</span>
        </span>
        <span className="tabular-nums">{option.year ?? "–"}</span>
        <span className="justify-self-start rounded-pill bg-muted px-1.5 text-2xs font-medium text-muted-foreground uppercase">
          {typeLabel(option.type)}
        </span>
        <span className="flex min-w-0 items-center gap-1.5">
          {option.originalLanguage !== null && <CodeBadge code={option.originalLanguage} />}
          <span className="truncate">{language}</span>
        </span>
        <span className={cn("flex items-center gap-1.5 tabular-nums", TONE_TEXT[tone])}>
          <span className="h-1.5 flex-1 overflow-hidden rounded-pill bg-muted" aria-hidden>
            <span className={cn("block h-full", TONE_BAR[tone])} style={{ width: `${percent}%` }} />
          </span>
          {percent} %
        </span>
      </button>
    </li>
  );
}

/**
 * The right side of the dialog (D48): the highlighted result's poster, title, year, type, TMDB
 * ID and original language, and "Use …". Its place is there from the start, so the dialog never
 * grows when the results come.
 */
export function TmdbPreview({ search, names }: { search: TmdbSearch; names: ReadonlyMap<string, string> }) {
  const active = search.active;
  if (!active) {
    return (
      <>
        <span className="flex aspect-[2/3] w-full items-center justify-center rounded-sm bg-muted text-muted-foreground">
          <ImageOff className="size-5" aria-hidden />
        </span>
        <p className="text-center text-xs text-muted-foreground">
          {search.hasKey ? "The poster of the highlighted result shows here." : "Posters show with a TMDB key."}
        </p>
      </>
    );
  }
  const code = active.originalLanguage;
  return (
    <>
      <Poster key={keyOf(active)} path={active.poster} size="w342" className="aspect-[2/3] w-full" />
      <p className="text-sm font-semibold">{active.title}</p>
      <p className="text-xs text-muted-foreground">
        {[active.year, typeLabel(active.type), `TMDB ${active.id}`].filter((part) => part !== null).join(" · ")}
      </p>
      <p className="flex flex-wrap items-center gap-1.5 text-xs text-muted-foreground">
        Original language
        <span className="inline-flex items-center gap-1 rounded-pill border px-1.5 py-0.5 text-foreground">
          {code !== null && <CodeBadge code={code} />}
          {languageLabel(names, code)}
        </span>
      </p>
      <Button size="sm" onClick={() => search.choose(active)}>
        {code === null ? "Use this match" : `Use ${languageLabel(names, code)} (${code})`}
      </Button>
      <p className="text-center text-2xs text-muted-foreground">Or click a row – it is used right away.</p>
    </>
  );
}
