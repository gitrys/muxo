import { useCallback, useEffect, useMemo, useRef, useState, type FormEvent, type KeyboardEvent } from "react";
import { Check, CircleAlert, Info, KeyRound, Loader2, RefreshCw, Search, TriangleAlert } from "lucide-react";
import {
  commands,
  type LibraryFile_Serialize,
  type SubdlAccount_Serialize as SubdlAccount,
  type SubdlFile_Serialize as SubdlFile,
  type SubdlQuery_Deserialize as SubdlQuery,
  type SubdlResult_Serialize as SubdlResult,
  type SubdlSubtitle_Serialize as SubdlSubtitle,
  type SubdlTitle_Serialize as SubdlTitle,
  type SubdlType,
  type TakeMode,
} from "@/bindings";
import { BackButton, type BackTarget } from "@/components/back-button";
import { SectionHeader } from "@/components/group-section-header";
import { CHIP, CHIP_OFF, CodeBadge } from "@/components/original-language-picker";
import { Button } from "@/components/ui/button";
import { useCollapsedGroups } from "@/hooks/use-collapsed-groups";
import { useSubdlDownloads } from "@/hooks/use-subdl-downloads";
import { useSubdlKey } from "@/hooks/use-subdl-key";
import { messageOf, unwrap } from "@/lib/backend";
import {
  EMPTY_FORM,
  cachedText,
  downloadBlocked,
  filterCounts,
  filterGroups,
  formOf,
  languageCode,
  missingLabel,
  missingTitle,
  queryOf,
  quotaText,
  resultColumns,
  titleLine,
  type ResultFilter,
  type SearchForm,
} from "@/lib/subdl";
import { blockedProps } from "@/lib/blocked";
import { MOVIES_SECTION, groupFiles, revealed, seasonLabel, type FileGroups } from "@/lib/file-groups";
import { cn } from "@/lib/utils";
import { SubtitleDetails } from "./subtitle-details";
import { SubtitleDownload } from "./subtitle-download";
import { SubtitleResults } from "./subtitle-results";

type SearchState =
  | { phase: "idle" }
  | { phase: "loading" }
  | { phase: "done"; result: SubdlResult }
  | { phase: "error"; message: string };

interface Language {
  code: string;
  on: boolean;
}

const FOCUS = "outline-hidden focus-visible:ring-2 focus-visible:ring-ring";
const NUMBER_FIELD = `h-8 rounded-md border bg-card px-2.5 text-sm tabular-nums placeholder:text-muted-foreground disabled:cursor-not-allowed disabled:opacity-60 ${FOCUS}`;

/** Digits-only field without the browser's spin buttons (style guide, "Zahlenfeld"). */
function NumberField(props: {
  label: string;
  value: string;
  maxLength: number;
  onChange: (value: string) => void;
  disabled?: boolean;
  title?: string;
}) {
  return (
    <input
      type="text"
      inputMode="numeric"
      aria-label={props.label}
      placeholder={props.label}
      maxLength={props.maxLength}
      disabled={props.disabled}
      title={props.title}
      value={props.value}
      onChange={(e) => props.onChange(e.target.value.replace(/\D/g, "").slice(0, props.maxLength))}
      className={cn(NUMBER_FIELD, "w-20")}
    />
  );
}

/** The languages of the rules for all listed files, for a search without a file. */
function languagesOfAll(files: readonly SubdlFile[]): Language[] {
  const codes: string[] = [];
  for (const file of files) for (const code of file.query.languages) if (!codes.includes(code)) codes.push(code);
  return codes.map((code) => ({ code, on: true }));
}

/** The listed files the backend gave, grouped like Main's file list (D160 addendum). */
function listedGroups(files: readonly LibraryFile_Serialize[], listed: readonly SubdlFile[]): FileGroups {
  const paths = new Set(listed.map((f) => f.path));
  return groupFiles(files.filter((f) => paths.has(f.path)));
}

const FILTERS: { id: ResultFilter; label: string }[] = [
  { id: "all", label: "All" },
  { id: "fits", label: "Fits your file" },
  { id: "hi", label: "HI" },
  { id: "nohi", label: "Without HI" },
];

/**
 * The "Online subtitles" tab (D71, Issue #12): search SubDL for a listed file or by title and
 * compare the results. Left the listed files with the subtitle languages they have and the ones
 * the rules want but they lack; in the middle the search and the results as a table by language
 * (D73); right (below on narrow windows) the chosen result and its download (D72).
 *
 * `files` tells when the list changed and how it is grouped (movies, series, seasons, as in Main);
 * what the tab shows of a file comes from the backend.
 * `request`: "Search subtitles online" from the file list, for that file.
 */
export function OnlineSubtitlesTab({
  active,
  files,
  request,
  onOpenSettings,
  back,
}: {
  active: boolean;
  files: readonly LibraryFile_Serialize[];
  request: { path: string; seq: number } | null;
  onOpenSettings: () => void;
  /** After a link was followed to this tab: where "Back to …" leads (D80). */
  back: BackTarget | null;
}) {
  const key = useSubdlKey(active);
  const hasKey = key.status !== null && key.status.state !== "none";
  const [subdlFiles, setSubdlFiles] = useState<SubdlFile[]>([]);
  /** False until the list was read once (or could not be): until then it says "Loading". */
  const [filesRead, setFilesRead] = useState(false);
  const [filesError, setFilesError] = useState<string | null>(null);
  // Its own collapsed sections, kept across starts and apart from Main's (D160 addendum).
  const collapse = useCollapsedGroups("onlineSubtitles");
  const latestCollapse = useRef(collapse);
  useEffect(() => {
    latestCollapse.current = collapse;
  });
  const [selectedPath, setSelectedPath] = useState<string | null>(null);
  const [form, setForm] = useState<SearchForm>(EMPTY_FORM);
  const [languages, setLanguages] = useState<Language[] | null>(null);
  const [newLanguage, setNewLanguage] = useState("");
  const [search, setSearch] = useState<SearchState>({ phase: "idle" });
  /** The last search sent, for Refresh and Retry. */
  const [last, setLast] = useState<{ query: SubdlQuery; path: string | null } | null>(null);
  const [filter, setFilter] = useState<ResultFilter>("all");
  const [selectedUrl, setSelectedUrl] = useState<string | null>(null);
  /** Only the newest search may show its answer. */
  const counter = useRef(0);
  /** The search shown: downloads and their switches belong to it (D73). */
  const [searchId, setSearchId] = useState(0);
  /** The last "Search subtitles online" taken. */
  const handled = useRef<number | null>(null);
  // While the status is read, a search is tried: without a key the backend says so.
  const canSearch = key.status?.state !== "none";
  /** The account's daily quotas (D72); `null` until read or when SubDL does not give them. */
  const [account, setAccount] = useState<SubdlAccount | null>(null);

  const refreshAccount = useCallback(() => {
    unwrap(() => commands.subdlAccount(), "The SubDL quota could not be read")
      .then(setAccount)
      .catch(() => setAccount(null));
  }, []);

  // Read when the tab is shown with a key; searches then count up here, downloads read it anew.
  useEffect(() => {
    if (active && hasKey) refreshAccount();
  }, [active, hasKey, refreshAccount]);

  const run = useCallback(async (query: SubdlQuery, path: string | null, refresh: boolean) => {
    const n = ++counter.current;
    setSearchId(n);
    setSearch({ phase: "loading" });
    setSelectedUrl(null);
    setLast({ query, path });
    try {
      const result = await unwrap(() => commands.subdlSearch(query, path, refresh), "The SubDL search failed");
      // The backend counted the search on the quota it last read (D85).
      setAccount((before) => result.account ?? before);
      if (n === counter.current) setSearch({ phase: "done", result });
    } catch (e: unknown) {
      if (n === counter.current) setSearch({ phase: "error", message: messageOf(e) });
    }
  }, []);

  const pickFile = useCallback(
    (file: SubdlFile) => {
      setSelectedPath(file.path);
      setForm(formOf(file));
      setLanguages(file.query.languages.map((code) => ({ code, on: true })));
      setFilter("all");
      if (canSearch) void run(file.query, file.path, false);
      else {
        counter.current++;
        setSearch({ phase: "idle" });
      }
    },
    [canSearch, run],
  );

  // The listed files as the backend sees them, again whenever the list changes while shown;
  // then the file of a "Search subtitles online" from the file list, once.
  useEffect(() => {
    if (!active) return;
    let current = true;
    unwrap(() => commands.subdlFiles(), "The files could not be read")
      .then((list) => {
        if (!current) return;
        setSubdlFiles(list);
        setFilesRead(true);
        setFilesError(null);
        if (request !== null && handled.current !== request.seq) {
          handled.current = request.seq;
          const file = list.find((f) => f.path === request.path);
          if (file) {
            pickFile(file);
            // The file asked for is in sight, also in a collapsed series or season.
            const { collapsed, set, ready } = latestCollapse.current;
            const all = listedGroups(files, list);
            const next = revealed(collapsed, all, file.path);
            if (ready && next !== collapsed) set(next, all);
          }
        }
      })
      .catch((e: unknown) => {
        if (!current) return;
        setFilesRead(true);
        setFilesError(messageOf(e));
      });
    return () => {
      current = false;
    };
  }, [active, files, request, pickFile]);

  const groups = useMemo(() => listedGroups(files, subdlFiles), [files, subdlFiles]);
  const byPath = useMemo(() => new Map(subdlFiles.map((f) => [f.path, f])), [subdlFiles]);
  const toggle = (id: string) => {
    const next = new Set(collapse.collapsed);
    if (!next.delete(id)) next.add(id);
    collapse.set(next, groups);
  };
  const selectedFile = subdlFiles.find((f) => f.path === selectedPath) ?? null;
  const shownLanguages = languages ?? languagesOfAll(subdlFiles);
  const chosen = shownLanguages.filter((l) => l.on).map((l) => l.code);

  const query = queryOf(form, chosen);
  const submit = (event: FormEvent) => {
    event.preventDefault();
    if (query !== null && hasKey) void run(query, selectedPath, false);
  };

  const openTitle = (title: SubdlTitle) => {
    const series = (title.type ?? form.type) === "tv";
    const season = series ? Number(form.season) || null : null;
    const episode = series ? Number(form.episode) || null : null;
    void run(
      {
        title: null,
        tmdbId: null,
        imdbId: null,
        sdId: title.sdId,
        type: title.type ?? form.type,
        year: null,
        season,
        episode,
        languages: chosen,
      },
      selectedPath,
      false,
    );
  };

  const toggleLanguage = (code: string) =>
    setLanguages(shownLanguages.map((l) => (l.code === code ? { ...l, on: !l.on } : l)));

  const addLanguage = () => {
    const code = languageCode(newLanguage);
    if (code === null) return;
    setLanguages(
      shownLanguages.some((l) => l.code === code)
        ? shownLanguages.map((l) => (l.code === code ? { ...l, on: true } : l))
        : [...shownLanguages, { code, on: true }],
    );
    setNewLanguage("");
  };

  const result = search.phase === "done" ? search.result : null;
  const shownGroups = useMemo(() => (result ? filterGroups(result.groups, filter) : []), [result, filter]);
  const counts = useMemo(() => (result ? filterCounts(result.groups) : null), [result]);
  const selectedSubtitle =
    result?.groups.flatMap((g) => g.subtitles).find((s) => s.url === selectedUrl) ?? null;
  // The file the shown search was for: "fits" and the downloads refer to it.
  const searchedFile = last?.path ? (subdlFiles.find((f) => f.path === last.path) ?? null) : null;
  const columns = useMemo(() => resultColumns(result?.groups ?? [], searchedFile !== null), [result, searchedFile]);
  const downloads = useSubdlDownloads(String(searchId), searchedFile, refreshAccount);
  const rowBlocked = downloadBlocked(searchedFile, hasKey);
  // A row button whose archive needs a choice or that failed shows that in the details.
  const downloadFromRow = async (subtitle: SubdlSubtitle, mode: TakeMode) => {
    const outcome = await downloads.run(subtitle, mode);
    if (outcome === "choose" || outcome === "error") setSelectedUrl(subtitle.url);
  };
  const tmdbLabel = selectedFile && form.text === selectedFile.searchText ? selectedFile.tmdbLabel : null;
  const blocked = !hasKey ? "Add your SubDL API key in Settings first" : query === null ? "Enter a title to search for" : undefined;

  /** The rows of a section, in its order; a file the backend did not give is left out. */
  const fileRows = (sectionFiles: readonly LibraryFile_Serialize[]) => (
    <ul className="flex flex-col gap-0.5">
      {sectionFiles.map((listed) => {
        const file = byPath.get(listed.path);
        if (file === undefined) return null;
        const selected = file.path === selectedPath;
        const missing = missingLabel(file.missing);
        return (
          <li key={file.path}>
            <button
              type="button"
              onClick={() => pickFile(file)}
              aria-current={selected ? "true" : undefined}
              title={file.path}
              className={cn(
                "flex w-full flex-col gap-0.5 rounded-md border border-transparent px-2.5 py-1.5 text-left transition-colors",
                "hover:bg-accent focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring",
                selected && "border-primary/50 bg-primary/10 hover:bg-primary/15",
              )}
            >
              <span className="truncate text-sm font-semibold">{file.name}</span>
              {/* Label and languages share one line; what does not fit wraps instead of being cut. */}
              <span className="flex min-w-0 flex-wrap items-center gap-x-1.5 gap-y-1">
                <span className="max-w-full truncate text-xs text-muted-foreground">{file.label}</span>
                {file.subtitleLanguages.map((l) => (
                  <span key={`${l.code}-${l.forced}`} title={l.forced ? `${l.name} (forced)` : l.name}>
                    <CodeBadge code={l.forced ? `${l.code} F` : l.code} />
                  </span>
                ))}
                {missing && (
                  <span
                    className="rounded-pill bg-warning/15 px-1.5 text-2xs font-medium text-warning"
                    title={missingTitle(file.missing)}
                  >
                    {missing}
                  </span>
                )}
              </span>
            </button>
          </li>
        );
      })}
    </ul>
  );

  return (
    <div className={cn("flex min-h-0 min-w-0 flex-1", !active && "hidden")}>
      <aside className="flex w-72 shrink-0 flex-col border-r" aria-label="Files to search for">
        <div className="flex flex-col gap-1 border-b px-3 pt-3 pb-2.5">
          {/* As high as the button, so nothing moves when "Back to …" comes (D80). */}
          <div className="flex min-h-8 items-center gap-2">
            <h2 className="mr-auto text-base leading-tight font-bold">Files</h2>
            {back !== null && <BackButton back={back} />}
          </div>
          <p className="text-xs text-muted-foreground">
            {!filesRead
              ? "Loading files…"
              : subdlFiles.length === 0
                ? "No files in the list"
                : `${subdlFiles.length} file${subdlFiles.length === 1 ? "" : "s"} · choose one to search`}
          </p>
        </div>
        {filesError && (
          <p role="alert" className="flex items-center gap-1.5 px-3 py-2 text-xs text-destructive">
            <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
            {filesError}
          </p>
        )}
        <div className="flex min-h-0 flex-1 flex-col overflow-y-auto p-1.5 scrollbar-gutter-stable">
          {!filesRead ? (
            <p className="flex items-center justify-center gap-2 px-4 py-10 text-sm text-muted-foreground">
              <Loader2 className="h-4 w-4 animate-spin" aria-hidden />
              Loading files…
            </p>
          ) : subdlFiles.length === 0 ? (
            <p className="flex flex-col items-center gap-2 px-4 py-10 text-center text-sm text-muted-foreground">
              Add files in Main, or search by title.
            </p>
          ) : (
            // The sections wait for the saved collapsed state, so they do not open and shut (D160).
            collapse.ready && (
              <>
                {groups.movies.length > 0 && (
                  <section aria-label="Movies" className="mb-2">
                    <SectionHeader
                      group={MOVIES_SECTION}
                      label="Movies"
                      count={groups.movies.length}
                      expanded={!collapse.collapsed.has(MOVIES_SECTION)}
                      onToggle={() => toggle(MOVIES_SECTION)}
                    />
                    {!collapse.collapsed.has(MOVIES_SECTION) && fileRows(groups.movies)}
                  </section>
                )}
                {groups.series.map((show) => (
                  <section key={show.id} aria-label={show.name} className="mb-2">
                    <SectionHeader
                      group={show.id}
                      label={show.name}
                      count={show.count}
                      expanded={!collapse.collapsed.has(show.id)}
                      onToggle={() => toggle(show.id)}
                    />
                    {!collapse.collapsed.has(show.id) &&
                      show.seasons.map((season) => (
                        <div key={season.id} role="group" aria-label={`${show.name}, ${seasonLabel(season.season)}`}>
                          <SectionHeader
                            group={season.id}
                            label={seasonLabel(season.season)}
                            count={season.files.length}
                            expanded={!collapse.collapsed.has(season.id)}
                            onToggle={() => toggle(season.id)}
                            level={2}
                          />
                          {!collapse.collapsed.has(season.id) && fileRows(season.files)}
                        </div>
                      ))}
                  </section>
                ))}
              </>
            )
          )}
        </div>
      </aside>

      <section className="flex min-h-0 min-w-0 flex-1 flex-col" aria-label="SubDL search">
        <form onSubmit={submit} className="flex flex-col gap-2.5 border-b px-4 py-3">
          <div className="flex flex-wrap items-center gap-2">
            <label
              className={cn(
                "flex h-8 min-w-48 flex-1 items-center gap-2 rounded-md border bg-card px-2.5 text-muted-foreground",
                "focus-within:ring-2 focus-within:ring-ring",
              )}
            >
              <Search className="h-4 w-4 shrink-0" aria-hidden />
              <span className="sr-only">Title</span>
              <input
                value={form.text}
                onChange={(e) => setForm({ ...form, text: e.target.value })}
                placeholder="Title, tmdb:ID or IMDb tt…"
                aria-describedby={tmdbLabel ? "subdl-tmdb-label" : undefined}
                className="min-w-0 flex-1 bg-transparent text-sm text-foreground outline-hidden placeholder:text-muted-foreground"
              />
              {tmdbLabel && (
                <span id="subdl-tmdb-label" className="max-w-56 truncate text-xs" title={tmdbLabel}>
                  {tmdbLabel}
                </span>
              )}
            </label>
            <div role="group" aria-label="Type" className="inline-flex rounded-lg bg-muted p-0.5">
              {(["movie", "tv"] as SubdlType[]).map((type) => (
                <button
                  key={type}
                  type="button"
                  aria-pressed={form.type === type}
                  onClick={() => setForm({ ...form, type })}
                  className={cn(
                    "h-7 rounded-md px-3 text-xs",
                    FOCUS,
                    form.type === type
                      ? "bg-card font-semibold text-foreground shadow-sm"
                      : "text-muted-foreground hover:text-foreground",
                  )}
                >
                  {type === "movie" ? "Movie" : "Series"}
                </button>
              ))}
            </div>
            <NumberField label="Year" maxLength={4} value={form.year} onChange={(year) => setForm({ ...form, year })} />
            <NumberField
              label="Season"
              maxLength={3}
              value={form.season}
              disabled={form.type !== "tv"}
              title={form.type !== "tv" ? "Only for series" : undefined}
              onChange={(season) => setForm({ ...form, season })}
            />
            <NumberField
              label="Episode"
              maxLength={4}
              value={form.episode}
              disabled={form.type !== "tv"}
              title={form.type !== "tv" ? "Only for series" : undefined}
              onChange={(episode) => setForm({ ...form, episode })}
            />
            {/* Blocked with its reason in the tooltip (style guide §7); `submit` checks the same. While
                a search runs it is off for real: the spinner says why. */}
            <Button
              type="submit"
              size="sm"
              {...blockedProps(blocked ?? null, "Search", undefined, "default")}
              disabled={search.phase === "loading"}
            >
              {search.phase === "loading" ? <Loader2 className="animate-spin" aria-hidden /> : <Search aria-hidden />}
              Search
            </Button>
          </div>
          <div className="flex flex-wrap items-center gap-1.5" role="group" aria-label="Languages">
            <span className="mr-1 text-xs text-muted-foreground">Languages</span>
            {shownLanguages.length === 0 && <span className="text-xs text-muted-foreground">All</span>}
            {shownLanguages.map((language) => (
              <button
                key={language.code}
                type="button"
                aria-pressed={language.on}
                onClick={() => toggleLanguage(language.code)}
                className={cn(
                  "inline-flex h-7 items-center gap-1 rounded-pill border pr-2.5 pl-2 text-xs",
                  FOCUS,
                  language.on
                    ? "border-primary bg-primary/10 font-semibold text-foreground"
                    : "border-border bg-card text-muted-foreground hover:bg-accent",
                )}
              >
                <Check className={cn("h-3.5 w-3.5", !language.on && "opacity-0")} aria-hidden />
                {language.code}
              </button>
            ))}
            <input
              value={newLanguage}
              onChange={(e) => setNewLanguage(e.target.value.replace(/[^a-z]/gi, "").slice(0, 2))}
              onKeyDown={(e: KeyboardEvent<HTMLInputElement>) => {
                if (e.key !== "Enter") return;
                // Enter adds the language here; it does not search.
                e.preventDefault();
                addLanguage();
              }}
              aria-label="Add a language (two letters, Enter)"
              title="Add a language: two letters such as FR, then Enter"
              placeholder="+ code"
              className={cn(
                "h-7 w-16 rounded-pill border bg-card px-2.5 font-mono text-xs uppercase placeholder:font-sans placeholder:normal-case placeholder:text-muted-foreground",
                FOCUS,
              )}
            />
            {selectedFile && (
              <span className="text-xs text-muted-foreground">From the rules for this file</span>
            )}
            {account && <QuotaLine account={account} />}
          </div>
        </form>

        {key.status !== null && !hasKey && (
          <div role="status" className="mx-4 mt-3 flex items-center gap-2.5 rounded-lg border bg-muted/40 px-3 py-2 text-sm">
            <KeyRound className="h-4 w-4 shrink-0 text-primary" aria-hidden />
            <span className="flex flex-col">
              <span className="font-semibold">SubDL needs an API key</span>
              <span className="text-muted-foreground">Add your free key from subdl.com to search for subtitles.</span>
            </span>
            <Button size="sm" variant="outline" className="ml-auto h-7 px-2 text-xs" onClick={onOpenSettings}>
              Open Settings › SubDL
            </Button>
          </div>
        )}

        {/* Results and details side by side; below 2xl (narrow window, high zoom) the details go
            below, so the table keeps room for its columns. Both reserve the scrollbar's room. */}
        <div className="flex min-h-0 flex-1 flex-col 2xl:flex-row">
          <div className="min-h-0 min-w-0 flex-1 overflow-auto scrollbar-gutter-stable" aria-live="polite">
            {search.phase === "idle" && hasKey && (
              <p className="flex flex-col items-center gap-2 px-4 py-10 text-center text-sm text-muted-foreground">
                Choose a file on the left, or type a title and press Search.
              </p>
            )}
            {search.phase === "loading" && (
              <p className="flex items-center justify-center gap-2 px-4 py-10 text-sm text-muted-foreground">
                <Loader2 className="h-4 w-4 animate-spin text-primary" aria-hidden />
                Searching SubDL…
              </p>
            )}
            {search.phase === "error" && (
              <div role="alert" className="mx-5 my-4 flex items-center gap-2.5 rounded-lg border border-destructive bg-destructive/10 px-3 py-2 text-sm">
                <CircleAlert className="h-4 w-4 shrink-0 text-destructive" aria-hidden />
                <span className="min-w-0 flex-1 select-text">{search.message}</span>
                {last && (
                  <Button
                    size="sm"
                    variant="outline"
                    className="h-7 px-2 text-xs"
                    onClick={() => void run(last.query, last.path, false)}
                  >
                    Try again
                  </Button>
                )}
              </div>
            )}
            {result && counts && last && (
              <ResultsHeader
                result={result}
                counts={counts}
                filter={filter}
                withFile={searchedFile !== null}
                onFilter={setFilter}
                onRefresh={() => void run(last.query, last.path, true)}
                onOpenTitle={openTitle}
              />
            )}
            {result && result.count === 0 && (
              <p className="flex flex-col items-center gap-2 px-4 py-10 text-center text-sm text-muted-foreground">
                SubDL has no subtitles for this search. Try other languages, or the title without year.
              </p>
            )}
            {result && result.count > 0 && shownGroups.length === 0 && (
              <p className="flex flex-col items-center gap-2 px-4 py-10 text-center text-sm text-muted-foreground">
                No result matches this filter.
                <Button size="sm" variant="outline" onClick={() => setFilter("all")}>
                  Show all
                </Button>
              </p>
            )}
            {result && shownGroups.length > 0 && (
              <SubtitleResults
                groups={shownGroups}
                columns={columns}
                selectedUrl={selectedUrl}
                onSelect={setSelectedUrl}
                phaseOf={downloads.phaseOf}
                blocked={rowBlocked}
                onDownload={(subtitle, mode) => void downloadFromRow(subtitle, mode)}
              />
            )}
          </div>
          {result && result.count > 0 && (
            <aside
              aria-label="Selected subtitle"
              className="max-h-[45%] shrink-0 overflow-y-auto border-t scrollbar-gutter-stable 2xl:max-h-none 2xl:w-[22.5rem] 2xl:border-t-0 2xl:border-l"
            >
              <SubtitleDetails subtitle={selectedSubtitle} fileName={searchedFile?.name ?? null} />
              {selectedSubtitle && (
                <SubtitleDownload subtitle={selectedSubtitle} file={searchedFile} hasKey={hasKey} downloads={downloads} />
              )}
            </aside>
          )}
        </div>
      </section>
    </div>
  );
}

/** SubDL's daily quota of the account (D72), in the warning colour from 90 % used. */
function QuotaLine({ account }: { account: SubdlAccount }) {
  const { text, warn } = quotaText(account);
  return (
    <span
      className={cn("ml-auto flex items-center gap-1 text-xs tabular-nums", warn ? "text-warning" : "text-muted-foreground")}
      title="SubDL’s daily quota of your account"
    >
      {warn && <TriangleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />}
      {text}
    </span>
  );
}

/** Count, pages, cache, notes, the filter and the other titles SubDL matched. */
function ResultsHeader({
  result,
  counts,
  filter,
  withFile,
  onFilter,
  onRefresh,
  onOpenTitle,
}: {
  result: SubdlResult;
  counts: Record<ResultFilter, number>;
  filter: ResultFilter;
  withFile: boolean;
  onFilter: (filter: ResultFilter) => void;
  onRefresh: () => void;
  onOpenTitle: (title: SubdlTitle) => void;
}) {
  const more = result.totalPages > result.pagesLoaded;
  const shown = result.titles[0];
  return (
    <div className="flex flex-col gap-2.5 px-5 pt-3 pb-2.5">
      <div className="flex flex-wrap items-baseline gap-x-2 gap-y-1">
        {shown && <span className="truncate text-base font-bold">{shown.name}</span>}
        {shown?.year != null && <span className="text-sm tabular-nums text-muted-foreground">{shown.year}</span>}
        <span className="text-xs tabular-nums text-muted-foreground">
          {titleLine(shown?.type ?? null, result.count)}
          {more && ` · ${result.pagesLoaded} of ${result.totalPages} pages loaded`}
        </span>
        {shown?.imdbId && <span className="font-mono text-2xs text-muted-foreground select-text">{shown.imdbId}</span>}
        <span className="ml-auto flex items-center gap-2 self-center text-xs text-muted-foreground">
          {result.cachedAtMs !== null && <span>{cachedText(result.cachedAtMs)} · no request used</span>}
          <Button size="sm" variant="ghost" className="h-7 px-2 text-xs" onClick={onRefresh} title="Ask SubDL again">
            <RefreshCw aria-hidden />
            Refresh
          </Button>
        </span>
      </div>
      {result.note && (
        <p className="flex items-center gap-1.5 text-xs text-muted-foreground">
          <Info className="h-3.5 w-3.5 shrink-0 text-primary" aria-hidden />
          {result.note}
        </p>
      )}
      {result.partial && (
        <p role="alert" className="flex items-center gap-1.5 text-xs text-warning">
          <TriangleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
          {result.partial}
        </p>
      )}
      {result.titles.length > 1 && (
        <div className="flex flex-wrap items-center gap-1.5">
          <span className="text-xs text-muted-foreground">SubDL found {result.titles.length} titles; the results are for the first.</span>
          {result.titles.slice(1, 8).map((title) => (
            <button
              key={title.sdId}
              type="button"
              onClick={() => onOpenTitle(title)}
              className={cn(CHIP, CHIP_OFF)}
              title="Search the subtitles of this title"
            >
              {title.name}
              {title.year !== null && <span className="tabular-nums opacity-70">{title.year}</span>}
            </button>
          ))}
        </div>
      )}
      {result.count > 0 && (
        // Exactly one is active: a segmented control (style guide, "Segment-Umschalter"), like Movie | Series.
        <div role="group" aria-label="Show" className="inline-flex flex-wrap self-start rounded-lg bg-muted p-0.5">
          {FILTERS.filter((f) => f.id !== "fits" || withFile).map((f) => (
            <button
              key={f.id}
              type="button"
              aria-pressed={filter === f.id}
              onClick={() => onFilter(f.id)}
              className={cn(
                "inline-flex h-7 items-center gap-1.5 rounded-md px-3 text-xs",
                FOCUS,
                filter === f.id
                  ? "bg-card font-semibold text-foreground shadow-sm"
                  : "text-muted-foreground hover:text-foreground",
              )}
            >
              {f.label}
              <span className="tabular-nums opacity-70">{counts[f.id]}</span>
            </button>
          ))}
        </div>
      )}
    </div>
  );
}
