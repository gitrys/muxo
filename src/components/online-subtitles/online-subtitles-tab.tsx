import {
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
  type FormEvent,
  type KeyboardEvent,
  type MouseEvent,
} from "react";
import { CircleAlert, CircleCheck, Info, KeyRound, Loader2, RefreshCw, Search, TriangleAlert } from "lucide-react";
import {
  commands,
  type KeyState,
  type LibraryFile_Serialize,
  type OnlineSource,
  type OpenSubtitlesQuota_Serialize as OpenSubtitlesQuota,
  type SubdlAccount_Serialize as SubdlAccount,
  type SubdlFile_Serialize as SubdlFile,
  type SubdlLanguageGroup_Serialize as SubdlGroup,
  type SubdlQuery_Deserialize as SubdlQuery,
  type SubdlResult_Serialize as SubdlResult,
  type SubdlSubtitle_Serialize as SubdlSubtitle,
  type SubdlTitle_Serialize as SubdlTitle,
  type SubdlType,
  type TakeMode,
} from "@/bindings";
import { BackButton, type BackTarget } from "@/components/back-button";
import { FileListAside } from "@/components/file-list-aside";
import { seriesTreeEntries, seriesTreeOf } from "@/components/file-list-menu";
import { SectionHeader } from "@/components/group-section-header";
import { CHIP, CHIP_OFF, useLanguageNames } from "@/components/original-language-picker";
import { SeasonSubtitlesDialog } from "@/components/season-subtitles-dialog";
import { Button } from "@/components/ui/button";
import { ContextMenu, ContextMenuContent, ContextMenuTrigger } from "@/components/ui/context-menu";
import { ContextMenuEntries } from "@/components/ui/menu-entries";
import { FilterChip, Pill, ToggleChip } from "@/components/ui/chip";
import { useCollapsedGroups } from "@/hooks/use-collapsed-groups";
import { useSubdlDownloads, type PackOutcome } from "@/hooks/use-subdl-downloads";
import { useOnlineSubtitlesSetting } from "@/hooks/use-online-subtitles-setting";
import { useOpenSubtitlesKey } from "@/hooks/use-opensubtitles-key";
import { useSubdlKey } from "@/hooks/use-subdl-key";
import { useJimakuKey } from "@/hooks/use-jimaku-key";
import { useSubSourceKey } from "@/hooks/use-subsource-key";
import { messageOf, refusalOf, unwrap } from "@/lib/backend";
import { languageLabel } from "@/lib/language-dialog";
import {
  EMPTY_FORM,
  actionsBlocked,
  cachedText,
  filterCounts,
  filterGroups,
  formOf,
  languageCode,
  mergeResults,
  listedForSearch,
  missingLabel,
  missingTitle,
  openSubtitlesDownloads,
  OPENSUBTITLES_QUOTA_UNKNOWN,
  openSubtitlesQuotaText,
  packSummary,
  packTakes,
  queryOf,
  quotaText,
  resultColumns,
  seasonSearch,
  sourceName,
  targetFile,
  titleLine,
  namesOf,
  noResultsNote,
  wantsJapanese,
  needsSevenZip,
  NEEDS_SEVEN_ZIP,
  type ResultFilter,
  type SearchForm,
} from "@/lib/subdl";
import { blockedProps } from "@/lib/blocked";
import { formatFrameRate } from "@/lib/frame-rate";
import { MOVIES_SECTION, groupFiles, revealed, seasonLabel, type FileGroups } from "@/lib/file-groups";
import { findSeason, type Season } from "@/lib/season-subtitles";
import { showToast } from "@/lib/toasts";
import { cn } from "@/lib/utils";
import { SeasonBestDialog } from "./season-best-dialog";
import { SubtitleDetails } from "./subtitle-details";
import { SubtitleDownload } from "./subtitle-download";
import { ServicePicker } from "./service-picker";
import { SubtitleResults } from "./subtitle-results";

type SearchState =
  | { phase: "idle" }
  | { phase: "loading" }
  /** `failed`: in a list from several, why a service gave nothing (D190). */
  | { phase: "done"; result: SubdlResult; failed: string[] }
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

/** The listed episodes of a season of `groups`, in episode order; empty when it is not listed. */
function seasonEpisodes(groups: FileGroups, id: string, byPath: ReadonlyMap<string, SubdlFile>): SubdlFile[] {
  const season = groups.series.flatMap((show) => show.seasons).find((s) => s.id === id);
  return season ? season.files.flatMap((f) => byPath.get(f.path) ?? []) : [];
}

/** "Search subtitles online" from Main: for a file, or for a whole season (D169). */
export type OnlineRequest = { kind: "file"; path: string; seq: number } | { kind: "season"; id: string; seq: number };

/** The search shown, for Refresh and Retry: for a listed file, a listed season (its episodes) or neither. */
interface LastSearch {
  /** The services it went to (D187; several in one list, D190, D199). */
  sources: readonly OnlineSource[];
  query: SubdlQuery;
  path: string | null;
  season: { id: string; paths: string[] } | null;
}

/**
 * One search on each of `sources` at once (D190): the answers, and why the others failed; with
 * one service its message alone, with more each named by its service.
 */
async function searchAll(
  sources: readonly OnlineSource[],
  query: SubdlQuery,
  path: string | null,
  season: LastSearch["season"],
  refresh: boolean,
): Promise<{ results: SubdlResult[]; failed: string[] }> {
  const searchOn = (of: OnlineSource) =>
    unwrap(() => {
      switch (of) {
        case "openSubtitles":
          return season !== null
            ? commands.opensubtitlesSearchSeason(query, season.paths, refresh)
            : commands.opensubtitlesSearch(query, path, refresh);
        case "subSource":
          return season !== null
            ? commands.subsourceSearchSeason(query, season.paths, refresh)
            : commands.subsourceSearch(query, path, refresh);
        case "jimaku":
          return season !== null
            ? commands.jimakuSearchSeason(query, season.paths, refresh)
            : commands.jimakuSearch(query, path, refresh);
        case "subdl":
          return season !== null
            ? commands.subdlSearchSeason(query, season.paths, refresh)
            : commands.subdlSearch(query, path, refresh);
      }
    }, `The ${sourceName(of)} search failed`);
  const answers = await Promise.allSettled(sources.map(searchOn));
  const results: SubdlResult[] = [];
  const failed: string[] = [];
  answers.forEach((answer, i) => {
    if (answer.status === "fulfilled") results.push(answer.value);
    else failed.push(sources.length > 1 ? `${sourceName(sources[i])}: ${messageOf(answer.reason)}` : messageOf(answer.reason));
  });
  return { results, failed };
}

const FILTERS: { id: ResultFilter; label: string }[] = [
  { id: "all", label: "All" },
  { id: "fits", label: "Fits your file" },
  { id: "hi", label: "HI" },
  { id: "nohi", label: "Without HI" },
];

/** The services searched before the setting was read, and when it holds none. */
const DEFAULT_SOURCES: readonly OnlineSource[] = ["subdl"];

/** What a service's key hint says, with where its free key comes from. */
const KEY_HINTS: Record<OnlineSource, string> = {
  subdl: "Add your free key from subdl.com to search for subtitles.",
  openSubtitles: "Add your free key from opensubtitles.com to search for subtitles.",
  subSource: "Add your free key from the API tab of your account on subsource.net to search for subtitles.",
  jimaku: "Add your free key from your account page on jimaku.cc to search for Japanese anime subtitles.",
};

/**
 * The "Online subtitles" tab (D71, Issue #12): search SubDL, OpenSubtitles (D187), SubSource (D194) or Jimaku (D195) for a listed
 * file or by title and
 * compare the results. Left the listed files with the subtitle languages they have and the ones
 * the rules want but they lack; in the middle the search and the results as a table by language
 * (D73); right (below on narrow windows) the chosen result and its download (D72).
 *
 * `files` tells when the list changed and how it is grouped (movies, series, seasons, as in Main);
 * what the tab shows of a file comes from the backend.
 * `request`: "Search subtitles online" from the file list, for that file or season (D169).
 * `isLocked`: an episode a pack cannot go to now (being written, as in D60); `onShowSeason`: the
 * toast after adding a pack shows the season in Main (D169 addendum).
 */
export function OnlineSubtitlesTab({
  active,
  files,
  request,
  isLocked,
  onShowSeason,
  onOpenSettings,
  sevenZip,
  onShowSevenZip,
  back,
}: {
  active: boolean;
  files: readonly LibraryFile_Serialize[];
  request: OnlineRequest | null;
  isLocked: (file: LibraryFile_Serialize) => boolean;
  onShowSeason: (seasonId: string) => void;
  /** Opens the settings page of the service's key. */
  onOpenSettings: (source: OnlineSource) => void;
  /** Whether 7-Zip was found, for RAR and 7z from Jimaku (D198); `null` while unknown. */
  sevenZip: boolean | null;
  /** Shows 7-Zip's card in Tools. */
  onShowSevenZip: () => void;
  /** After a link was followed to this tab: where "Back to …" leads (D80). */
  back: BackTarget | null;
}) {
  // The services searched, ticked in the tab and kept across starts (D187, D199).
  const online = useOnlineSubtitlesSetting();
  const stored = online.value?.sources;
  // In `useMemo`: a fresh array read after other hooks stops the React Compiler (D196).
  const sources = useMemo(() => (stored === undefined || stored.length === 0 ? DEFAULT_SOURCES : stored), [stored]);
  const service = namesOf(sources);
  const subdlKey = useSubdlKey(active);
  const openSubtitlesKey = useOpenSubtitlesKey(active);
  const subSourceKey = useSubSourceKey(active);
  const jimakuKey = useJimakuKey(active);
  const keyStates: Record<OnlineSource, KeyState | null> = {
    subdl: subdlKey.status?.state ?? null,
    openSubtitles: openSubtitlesKey.status?.state ?? null,
    subSource: subSourceKey.status?.state ?? null,
    jimaku: jimakuKey.status?.state ?? null,
  };
  /** Whether a service has a key; while its status is read, a search is tried (the backend says so). */
  const keyed = (of: OnlineSource) => keyStates[of] !== "none";
  const hasKeyOf = (of: OnlineSource) => keyStates[of] !== null && keyStates[of] !== "none";
  /** The first service searched that lacks its key, for the hint with the way to its settings. */
  // Written out, not with `Array.find`: that made the React Compiler drop the tab's callbacks (D190).
  const searched = sources;
  /** Whether the search counts on SubDL's or OpenSubtitles' quota (D190). */
  const searchesSubdl = searched.includes("subdl");
  const searchesOpenSubtitles = searched.includes("openSubtitles");
  const missingKey: OnlineSource | null =
    searched.includes("subdl") && keyStates.subdl === "none"
      ? "subdl"
      : searched.includes("openSubtitles") && keyStates.openSubtitles === "none"
        ? "openSubtitles"
        : searched.includes("subSource") && keyStates.subSource === "none"
          ? "subSource"
          : searched.includes("jimaku") && keyStates.jimaku === "none"
            ? "jimaku"
            : null;
  const hasKey = searched.some(hasKeyOf);
  const hasSubdlKey = hasKeyOf("subdl");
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
  /** A season chosen to search as a whole (D169); never together with `selectedPath`. */
  const [selectedSeason, setSelectedSeason] = useState<string | null>(null);
  const [form, setForm] = useState<SearchForm>(EMPTY_FORM);
  const [languages, setLanguages] = useState<Language[] | null>(null);
  const [newLanguage, setNewLanguage] = useState("");
  const [search, setSearch] = useState<SearchState>({ phase: "idle" });
  /** The last search sent, for Refresh and Retry. */
  const [last, setLast] = useState<LastSearch | null>(null);
  const [filter, setFilter] = useState<ResultFilter>("all");
  const [selectedUrl, setSelectedUrl] = useState<string | null>(null);
  /** A fetched pack in the season dialog (D169 addendum): which subtitle goes to which episode. */
  const [packFor, setPackFor] = useState<{ subtitle: SubdlSubtitle; season: Season; entries: string[] } | null>(null);
  /** A language's best result per episode in its dialog (D169 addendum). */
  const [bestFor, setBestFor] = useState<{ group: SubdlGroup; season: Season } | null>(null);
  /** The best results of a language being added, one after the other; `key` stops it. */
  const [batch, setBatch] = useState<{ key: string; language: string; done: number; total: number } | null>(null);
  /** Only the newest search may show its answer. */
  const counter = useRef(0);
  /** The search shown: downloads and their switches belong to it (D73). */
  const [searchId, setSearchId] = useState(0);
  /** The last "Search subtitles online" taken. */
  const handled = useRef<number | null>(null);
  // While the status is read, a search is tried: without a key the backend says so.
  const canSearch = searched.some(keyed);
  /** Which services have a key now, for `run` (it keeps no state). */
  const keyedNow = useRef<(of: OnlineSource) => boolean>(() => true);
  useEffect(() => {
    keyedNow.current = keyed;
  });
  /** The account's daily quotas (D72); `null` until read or when SubDL does not give them. */
  const [account, setAccount] = useState<SubdlAccount | null>(null);

  /** OpenSubtitles' downloads left (D187); `null` until it said. */
  const [openSubtitlesQuota, setOpenSubtitlesQuota] = useState<OpenSubtitlesQuota | null>(null);
  /** Whether the downloads left were asked for once, and why that failed (D189). */
  const [openSubtitlesQuotaRead, setOpenSubtitlesQuotaRead] = useState(false);
  const [openSubtitlesQuotaError, setOpenSubtitlesQuotaError] = useState<string | null>(null);
  const hasOpenSubtitlesKey = hasKeyOf("openSubtitles");
  const refreshSubdlAccount = useCallback(() => {
    unwrap(() => commands.subdlAccount(), "The SubDL quota could not be read")
      .then(setAccount)
      .catch(() => setAccount(null));
  }, []);
  const refreshOpenSubtitlesQuota = useCallback(() => {
    unwrap(() => commands.opensubtitlesAccount(), "The OpenSubtitles downloads could not be read")
      .then((quota) => {
        setOpenSubtitlesQuota(quota);
        setOpenSubtitlesQuotaError(null);
      })
      .catch((e: unknown) => {
        setOpenSubtitlesQuota(null);
        setOpenSubtitlesQuotaError(e instanceof Error ? e.message : String(e));
      })
      .finally(() => setOpenSubtitlesQuotaRead(true));
  }, []);
  /** After a download: the quotas of the services searched (D190); SubSource and Jimaku count none. */
  const refreshAccount =
    searchesSubdl && searchesOpenSubtitles
      ? () => {
          refreshSubdlAccount();
          refreshOpenSubtitlesQuota();
        }
      : searchesOpenSubtitles
        ? refreshOpenSubtitlesQuota
        : searchesSubdl
          ? refreshSubdlAccount
          : () => {};

  // Read when the tab is shown with a key; searches then count up here, downloads read it anew.
  useEffect(() => {
    if (active && hasSubdlKey) refreshSubdlAccount();
  }, [active, hasSubdlKey, refreshSubdlAccount]);
  useEffect(() => {
    if (active && hasOpenSubtitlesKey) refreshOpenSubtitlesQuota();
  }, [active, hasOpenSubtitlesKey, refreshOpenSubtitlesQuota]);

  const run = useCallback(async ({ sources, query, path, season }: LastSearch, refresh: boolean) => {
    const n = ++counter.current;
    setSearchId(n);
    setSearch({ phase: "loading" });
    setSelectedUrl(null);
    setLast({ sources, query, path, season });
    // Several: those with a key, at once; one that fails leaves the others' results (D190). One
    // alone, or none with a key, is asked anyway: the backend says why it cannot search.
    // Jimaku has Japanese only: without it among the languages it is left out, unless alone (D196).
    const withKey = sources.filter((s) => keyedNow.current(s));
    const asked = sources.length === 1 || withKey.length === 0 ? sources : withKey;
    const withoutJimaku = asked.filter((s) => s !== "jimaku");
    const goTo = wantsJapanese(query.languages) || withoutJimaku.length === 0 ? asked : withoutJimaku;
    const { results, failed } = await searchAll(goTo, query, path, season, refresh);
    // The backend counted a SubDL search on the quota it last read (D85).
    const subdl = results.find((r) => r.source === "subdl");
    if (subdl) setAccount((before) => subdl.account ?? before);
    if (n === counter.current) {
      setSearch(
        results.length === 0
          ? { phase: "error", message: failed.length > 0 ? failed.join(" · ") : "Add an API key in Settings first" }
          : { phase: "done", result: results.length === 1 ? results[0] : mergeResults(results, query.languages), failed },
      );
    }
  }, []);

  const pickFile = useCallback(
    (file: SubdlFile) => {
      setSelectedPath(file.path);
      setSelectedSeason(null);
      setForm(formOf(file));
      setLanguages(file.query.languages.map((code) => ({ code, on: true })));
      setFilter("all");
      if (canSearch) void run({ sources, query: file.query, path: file.path, season: null }, false);
      else {
        counter.current++;
        setSearch({ phase: "idle" });
      }
    },
    [canSearch, run, sources],
  );

  /** One search for all listed episodes of a season (D169). */
  const pickSeason = useCallback(
    (id: string, episodes: readonly SubdlFile[]) => {
      const start = seasonSearch(episodes);
      if (start === null) return;
      setSelectedPath(null);
      setSelectedSeason(id);
      setForm(start.form);
      setLanguages(start.query.languages.map((code) => ({ code, on: true })));
      setFilter("all");
      if (canSearch) {
        void run({ sources, query: start.query, path: null, season: { id, paths: episodes.map((e) => e.path) } }, false);
      } else {
        counter.current++;
        setSearch({ phase: "idle" });
      }
    },
    [canSearch, run, sources],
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
          const all = listedGroups(files, list);
          let shown: string | null = null;
          if (request.kind === "file") {
            const file = list.find((f) => f.path === request.path);
            if (file) {
              pickFile(file);
              shown = file.path;
            }
          } else {
            const episodes = seasonEpisodes(all, request.id, new Map(list.map((f) => [f.path, f])));
            if (episodes.length > 0) {
              pickSeason(request.id, episodes);
              shown = episodes[0].path;
            }
          }
          // The file or season asked for is in sight, also in a collapsed series or season.
          const { collapsed, set, ready } = latestCollapse.current;
          const next = shown === null ? collapsed : revealed(collapsed, all, shown);
          if (ready && next !== collapsed) set(next, all);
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
  }, [active, files, request, pickFile, pickSeason]);

  const groups = useMemo(() => listedGroups(files, subdlFiles), [files, subdlFiles]);
  // Only the files that miss a subtitle, unless the user asks for all (W5, D208).
  // All files by default: a file whose subtitle is there may still need a better one (D215).
  const [onlyMissing, setOnlyMissing] = useState(false);
  const missingCount = subdlFiles.filter((f) => f.missing.length > 0).length;
  const byPath = useMemo(() => new Map(subdlFiles.map((f) => [f.path, f])), [subdlFiles]);
  const toggle = (id: string) => {
    const next = new Set(collapse.collapsed);
    if (!next.delete(id)) next.add(id);
    collapse.set(next, groups);
  };
  const selectedFile = subdlFiles.find((f) => f.path === selectedPath) ?? null;
  const seasonFiles = selectedSeason === null ? [] : seasonEpisodes(groups, selectedSeason, byPath);
  const kept = new Set([...(selectedPath === null ? [] : [selectedPath]), ...seasonFiles.map((f) => f.path)]);
  const visibleGroups = listedGroups(files, listedForSearch(subdlFiles, onlyMissing, kept));
  /** The heading the menu was opened on: "Expand all" / "Collapse all" for its series, as in Main. */
  const [menuGroup, setMenuGroup] = useState<string | null>(null);
  const treeFor = (group: string | null) =>
    seriesTreeOf(visibleGroups, group, collapse.collapsed, (next) => collapse.set(next, groups));
  const menuTree = treeFor(menuGroup);
  // A series or season heading has a menu; elsewhere preventDefault keeps Radix from opening one.
  function onListMenu(event: MouseEvent) {
    const group = (event.target as Element).closest<HTMLElement>("[data-group]")?.dataset.group ?? null;
    if (treeFor(group) === null) {
      event.preventDefault();
      return;
    }
    setMenuGroup(group);
  }
  /** The frame rate of a file's first video track, to tell which subtitles fit (W5). */
  const fpsOf = (path: string) => {
    const status = files.find((f) => f.path === path)?.status;
    return status?.status === "ready"
      ? formatFrameRate(status.tracks.find((t) => t.kind === "video")?.frameDurationNs)
      : null;
  };
  /** The season chosen with its listed episodes, or `null` when none is. */
  const seasonTarget = selectedSeason === null ? null : { id: selectedSeason, paths: seasonFiles.map((f) => f.path) };
  const shownLanguages = languages ?? languagesOfAll(subdlFiles);
  const chosen = shownLanguages.filter((l) => l.on).map((l) => l.code);

  const query = queryOf(form, chosen);
  const submit = (event: FormEvent) => {
    event.preventDefault();
    if (query !== null && hasKey) void run({ sources, query, path: selectedPath, season: seasonTarget }, false);
  };

  /** Changes the services; the search shown goes to them at once, when one has a key (D199). */
  const chooseSources = async (next: OnlineSource[]) => {
    if (next.length === sources.length && next.every((s) => sources.includes(s))) return;
    const saved = await online.change({ sources: next });
    if (!saved) return;
    if (last !== null && next.some(keyed)) void run({ ...last, sources: next }, false);
    else {
      counter.current++;
      setSearch({ phase: "idle" });
      setSelectedUrl(null);
    }
  };

  /** Searches a title a service matched, at that service: its id means nothing to another (D194). */
  const openTitle = (title: SubdlTitle) => {
    const series = (title.type ?? form.type) === "tv";
    const season = series ? Number(form.season) || null : null;
    const episode = series ? Number(form.episode) || null : null;
    void run(
      {
        sources: [title.source],
        query: {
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
        path: selectedPath,
        season: seasonTarget,
      },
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
  const { names: languageNames } = useLanguageNames();
  const nameOfLanguage = (code: string) => {
    const name = languageLabel(languageNames, code.toLowerCase());
    return name === code.toLowerCase() ? code : name;
  };
  // The languages picked in the quick filter (W7, D208); none: all. Codes a new search lacks do not count.
  const [pickedLanguages, setPickedLanguages] = useState<ReadonlySet<string>>(new Set());
  const resultLanguages = (result?.groups ?? []).map((g) => ({
    code: g.code,
    name: g.name,
    count: g.subtitles.length,
    on: pickedLanguages.has(g.code),
  }));
  const languagePicked = resultLanguages.some((l) => l.on);
  const toggleResultLanguage = (code: string) =>
    setPickedLanguages((current) => {
      const next = new Set(current);
      if (!next.delete(code)) next.add(code);
      return next;
    });
  const shownGroups = useMemo(
    () =>
      result
        ? filterGroups(result.groups, filter).filter((g) => !languagePicked || pickedLanguages.has(g.code))
        : [],
    [result, filter, languagePicked, pickedLanguages],
  );
  const counts = useMemo(() => (result ? filterCounts(result.groups) : null), [result]);
  const selectedSubtitle =
    result?.groups.flatMap((g) => g.subtitles).find((s) => s.url === selectedUrl) ?? null;
  // The file the shown search was for: "fits" and the downloads refer to it. A search for a
  // season gives each result the listed episodes it covers and fits instead (D169).
  const searchedFile = last?.path ? (subdlFiles.find((f) => f.path === last.path) ?? null) : null;
  const seasonShown = last?.season != null;
  const columns = useMemo(
    () => resultColumns(result?.groups ?? [], searchedFile !== null, seasonShown),
    [result, searchedFile, seasonShown],
  );
  const fileOf = (subtitle: SubdlSubtitle) => targetFile(subtitle, searchedFile, seasonShown, byPath);
  /** A RAR or 7z file from Jimaku while 7-Zip is missing: blocked up front, not at the download (D198). */
  const lacksSevenZip = (subtitle: SubdlSubtitle) => sevenZip === false && needsSevenZip(subtitle);
  // In a list from several, each result needs the key of its own service (D190).
  const blockedOf = (subtitle: SubdlSubtitle) =>
    lacksSevenZip(subtitle)
      ? { add: NEEDS_SEVEN_ZIP, export: NEEDS_SEVEN_ZIP }
      : actionsBlocked(
          fileOf(subtitle),
          hasKeyOf(subtitle.source),
          seasonShown ? subtitle.covers : null,
          sourceName(subtitle.source),
        );
  const openOnJimaku = (subtitle: SubdlSubtitle) =>
    void refusalOf(() => commands.jimakuOpenPage(subtitle.url), "Opening the Jimaku page failed").then((refusal) => {
      if (refusal !== null) showToast(refusal, "warning");
    });
  /** In a search for a season, how many listed episodes a pack covers; `null` for any other result. */
  const packOf = (subtitle: SubdlSubtitle) => (seasonShown && subtitle.covers.length > 1 ? subtitle.covers.length : null);
  const downloads = useSubdlDownloads(String(searchId), fileOf, refreshAccount);

  /** The season the shown search was for, with its listed episodes; `null` for any other search. */
  const shownSeason = (): Season | null => {
    const id = last?.season?.id;
    if (id === undefined) return null;
    return findSeason(
      files.filter((f) => byPath.has(f.path)),
      id,
      isLocked,
    );
  };

  /** One toast for the season after adding a pack or the best results (D169 addendum). */
  const seasonToast = (season: Season, outcome: PackOutcome) => {
    const episode = (path: string) => season.episodes.find((e) => e.path === path)?.label.split(" · ")[0] ?? path;
    const { text, tone } = packSummary(
      season.title,
      outcome.added,
      outcome.failed.map((f) => ({ episode: episode(f.path), message: f.message })),
      outcome.stopped,
      outcome.choose.map(episode),
    );
    showToast(text, tone, outcome.added.length > 0 ? { label: "Show in Main", run: () => onShowSeason(season.id) } : undefined);
  };

  /** Fetches a pack once and opens the season dialog with its subtitles (D169 addendum). */
  const openPack = async (subtitle: SubdlSubtitle) => {
    const season = shownSeason();
    if (season === null) return;
    const entries = await downloads.fetchPack(subtitle);
    // A failed download shows in the details, with "Try again".
    if (entries === null) setSelectedUrl(subtitle.url);
    else setPackFor({ subtitle, season, entries });
  };

  /** Adds the pack as the dialog assigned it, then one toast for the season. */
  const addPack = async (subtitle: SubdlSubtitle, season: Season, groups: { path: string; files: string[] }[]) => {
    seasonToast(season, await downloads.addPack(subtitle, packTakes(groups)));
  };

  /** All results of a language, whatever the filter shows: the dialog offers each of them. */
  const wholeGroup = (group: SubdlGroup) => result?.groups.find((g) => g.code === group.code) ?? group;

  /** "Add to episodes…" of a language: why it cannot start now, or `null`. */
  const bestBlocked = (group: SubdlGroup): string | null => {
    if (!hasKey) return `Add your ${service} API key in Settings first`;
    if (batch !== null) return `${batch.language} subtitles are being added`;
    if (!wholeGroup(group).subtitles.some((s) => s.covers.length === 1)) {
      return "No result here is for one listed episode alone";
    }
    return null;
  };

  /** Adds the best result chosen for each episode, one after the other, then one toast. */
  const addBest = async (group: SubdlGroup, season: Season, subtitles: SubdlSubtitle[]) => {
    const key = `best:${group.code}`;
    const progress = (done: number, total: number) => setBatch({ key, language: group.name, done, total });
    progress(0, subtitles.length);
    const outcome = await downloads.addEach(subtitles, key, progress);
    setBatch(null);
    seasonToast(season, outcome);
  };
  // "Same release" names the file it was made for: the searched one, or an episode of the season.
  const fitName = seasonShown
    ? (byPath.get(selectedSubtitle?.fitsPaths[0] ?? "")?.name ?? null)
    : (searchedFile?.name ?? null);
  // A row button whose archive needs a choice or that failed shows that in the details.
  const downloadFromRow = async (subtitle: SubdlSubtitle, mode: TakeMode) => {
    if (mode === "addToFile" && packOf(subtitle) !== null) return openPack(subtitle);
    const outcome = await downloads.run(subtitle, mode);
    if (outcome === "choose" || outcome === "error") setSelectedUrl(subtitle.url);
  };
  const formFile = selectedFile ?? (seasonFiles.length > 0 ? seasonFiles[0] : null);
  const tmdbLabel = formFile && form.text === formFile.searchText ? formFile.tmdbLabel : null;
  const blocked = !hasKey
    ? `Add your ${service} API key in Settings first`
    : query === null
      ? "Enter a title to search for"
      : undefined;

  /** The rows of a section, in its order; a file the backend did not give is left out. */
  const fileRows = (sectionFiles: readonly LibraryFile_Serialize[]) => (
    <ul className="flex flex-col gap-0.5">
      {sectionFiles.map((listed) => {
        const file = byPath.get(listed.path);
        if (file === undefined) return null;
        const selected = file.path === selectedPath;
        const missing = missingLabel(file.missing);
        const fps = fpsOf(file.path);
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
                {/* Only what is missing shows (D215); the subtitles it has are in the tooltip. */}
                <span
                  className="max-w-full truncate text-xs text-muted-foreground"
                  title={
                    file.subtitleLanguages.length === 0
                      ? "No subtitles yet"
                      : `Has: ${file.subtitleLanguages.map((l) => (l.forced ? `${l.name} (forced)` : l.name)).join(", ")}`
                  }
                >
                  {file.label}
                  {fps !== null && ` · ${fps}`}
                </span>
                {missing && (
                  <Pill tone="warning" title={missingTitle(file.missing)}>
                    {missing}
                  </Pill>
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
      <FileListAside label="Files to search for">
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
          {filesRead && subdlFiles.length > 0 && (
            <div role="group" aria-label="Show" className="flex gap-1 pt-1">
              <FilterChip active={!onlyMissing} count={subdlFiles.length} onClick={() => setOnlyMissing(false)}>
                Show all
              </FilterChip>
              <FilterChip active={onlyMissing} count={missingCount} onClick={() => setOnlyMissing(true)}>
                Only missing
              </FilterChip>
            </div>
          )}
        </div>
        {filesError && (
          <p role="alert" className="flex items-center gap-1.5 px-3 py-2 text-xs text-destructive">
            <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
            {filesError}
          </p>
        )}
        <ContextMenu onOpenChange={(open) => !open && setMenuGroup(null)}>
          <ContextMenuTrigger asChild>
            <div
              className="flex min-h-0 flex-1 flex-col overflow-y-auto p-1.5 scrollbar-gutter-stable"
              onContextMenu={onListMenu}
            >
              {!filesRead ? (
                <p className="flex items-center justify-center gap-2 px-4 py-10 text-sm text-muted-foreground">
                  <Loader2 className="h-4 w-4 animate-spin" aria-hidden />
                  Loading files…
                </p>
              ) : subdlFiles.length === 0 ? (
                <p className="flex flex-col items-center gap-2 px-4 py-10 text-center text-sm text-muted-foreground">
                  Add files in Main, or search by title.
                </p>
              ) : visibleGroups.movies.length === 0 && visibleGroups.series.length === 0 ? (
                // Every file has what the rules want (G28): said plainly, with the way to all files.
                <div className="flex flex-col items-center gap-3 px-4 py-10 text-center text-sm text-muted-foreground">
                  <CircleCheck className="h-5 w-5 text-success" aria-hidden />
                  Every file has the subtitles your profiles ask for.
                  <Button size="sm" variant="outline" onClick={() => setOnlyMissing(false)}>
                    Show all files
                  </Button>
                </div>
              ) : (
                // The sections wait for the saved collapsed state, so they do not open and shut (D160).
                collapse.ready && (
                  <>
                    {visibleGroups.movies.length > 0 && (
                      <section aria-label="Movies" className="mb-2">
                        <SectionHeader
                          group={MOVIES_SECTION}
                          label="Movies"
                          count={visibleGroups.movies.length}
                          expanded={!collapse.collapsed.has(MOVIES_SECTION)}
                          onToggle={() => toggle(MOVIES_SECTION)}
                        />
                        {!collapse.collapsed.has(MOVIES_SECTION) && fileRows(visibleGroups.movies)}
                      </section>
                    )}
                    {visibleGroups.series.map((show) => (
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
                                selected={season.id === selectedSeason}
                                onSelect={() => pickSeason(season.id, seasonEpisodes(groups, season.id, byPath))}
                                selectTitle={`Search subtitles for all episodes of ${show.name}, ${seasonLabel(season.season)}`}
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
          </ContextMenuTrigger>
          {menuTree !== null && (
            <ContextMenuContent className="min-w-44">
              <ContextMenuEntries entries={seriesTreeEntries(menuTree)} />
            </ContextMenuContent>
          )}
        </ContextMenu>
      </FileListAside>

      <section className="flex min-h-0 min-w-0 flex-1 flex-col" aria-label={`${service} search`}>
        <form onSubmit={submit} className="flex flex-col gap-2.5 border-b px-4 py-3">
          <div className="flex flex-wrap items-center gap-2">
            {/* A list, not segments: it stays one field wide however many services come (D194, D199). */}
            <ServicePicker
              chosen={sources}
              noKey={(of) => keyStates[of] === "none"}
              disabled={online.value === null || online.busy}
              onChange={(next) => void chooseSources(next)}
            />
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
              <ToggleChip key={language.code} on={language.on} onClick={() => toggleLanguage(language.code)}>
                {language.code}
              </ToggleChip>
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
            {(selectedFile || selectedSeason) && (
              <span className="text-xs text-muted-foreground">
                {selectedFile ? "From the rules for this file" : "From the rules for these episodes"}
              </span>
            )}
            {account && searchesSubdl && <QuotaLine account={account} />}
            {searchesOpenSubtitles && hasOpenSubtitlesKey && openSubtitlesQuotaRead && (
              <OpenSubtitlesQuotaLine quota={openSubtitlesQuota} error={openSubtitlesQuotaError} />
            )}
          </div>
          {online.error && (
            <p role="alert" className="flex items-center gap-1.5 text-xs text-destructive">
              <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
              {online.error}
            </p>
          )}
        </form>

        {missingKey !== null && (
          <div role="status" className="mx-4 mt-3 flex items-center gap-2.5 rounded-lg border bg-muted/40 px-3 py-2 text-sm">
            <KeyRound className="h-4 w-4 shrink-0 text-primary" aria-hidden />
            <span className="flex flex-col">
              <span className="font-semibold">{sourceName(missingKey)} needs an API key</span>
              <span className="text-muted-foreground">
                {KEY_HINTS[missingKey]}
                {searched.length > 1 && hasKey && " Until then only the others are searched."}
              </span>
            </span>
            <Button size="sm" variant="outline" className="ml-auto h-7 px-2 text-xs" onClick={() => onOpenSettings(missingKey)}>
              Open Settings › {sourceName(missingKey)}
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
                Searching {service}…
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
                    onClick={() => void run(last, false)}
                  >
                    Try again
                  </Button>
                )}
              </div>
            )}
            {search.phase === "done" &&
              search.failed.map((message) => (
                <p
                  key={message}
                  role="alert"
                  className="mx-5 mt-3 flex items-center gap-1.5 text-xs text-destructive"
                >
                  <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
                  <span className="select-text">{message}</span>
                </p>
              ))}
            {result && counts && last && (
              <ResultsHeader
                result={result}
                service={namesOf(last.sources)}
                counts={counts}
                filter={filter}
                fitLabel={seasonShown ? "Fits an episode" : searchedFile !== null ? "Fits your file" : null}
                onFilter={setFilter}
                onRefresh={() => void run(last, true)}
                onOpenTitle={openTitle}
                noResults={noResultsNote(result, last.query.languages, nameOfLanguage)}
                languages={resultLanguages}
                onLanguage={toggleResultLanguage}
              />
            )}
            {result && result.count === 0 && (
              <p className="flex flex-col items-center gap-2 px-4 py-10 text-center text-sm text-muted-foreground">
                {last ? namesOf(last.sources) : service} has no subtitles for this search. Try other languages, or the title without year.
              </p>
            )}
            {batch !== null && (
              <div role="status" className="mx-5 mb-2 flex items-center gap-2 rounded-lg border bg-muted/40 px-3 py-1.5 text-xs">
                <Loader2 className="h-3.5 w-3.5 shrink-0 animate-spin text-primary" aria-hidden />
                <span className="tabular-nums">
                  Adding {batch.language} subtitles: {batch.done + 1} of {batch.total}…
                </span>
                <Button
                  size="sm"
                  variant="ghost"
                  className="ml-auto h-7 px-2 text-xs"
                  title="Stop after the subtitle being added"
                  onClick={() => downloads.stop(batch.key)}
                >
                  Cancel
                </Button>
              </div>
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
                blockedOf={blockedOf}
                groupAction={
                  seasonShown
                    ? {
                        blockedOf: bestBlocked,
                        onRun: (group) => {
                          const season = shownSeason();
                          if (season !== null) setBestFor({ group: wholeGroup(group), season });
                        },
                      }
                    : null
                }
                onDownload={(subtitle, mode) => void downloadFromRow(subtitle, mode)}
              />
            )}
          </div>
          {result && result.count > 0 && (
            <aside
              aria-label="Selected subtitle"
              className="max-h-[45%] shrink-0 overflow-y-auto border-t scrollbar-gutter-stable 2xl:max-h-none 2xl:w-[22.5rem] 2xl:border-t-0 2xl:border-l"
            >
              <SubtitleDetails subtitle={selectedSubtitle} fileName={fitName} />
              {selectedSubtitle && (
                <SubtitleDownload
                  subtitle={selectedSubtitle}
                  file={fileOf(selectedSubtitle)}
                  blocked={blockedOf(selectedSubtitle)}
                  pack={packOf(selectedSubtitle)}
                  onAddPack={() => void openPack(selectedSubtitle)}
                  downloads={downloads}
                  sevenZip={
                    lacksSevenZip(selectedSubtitle)
                      ? { onShow: onShowSevenZip, onOpenPage: () => openOnJimaku(selectedSubtitle) }
                      : null
                  }
                />
              )}
            </aside>
          )}
        </div>
      </section>
      {bestFor !== null && (
        <SeasonBestDialog
          season={bestFor.season}
          group={bestFor.group}
          files={byPath}
          service={namesOf(sources)}
          downloads={
            // A list from several counts on several quotas: the dialog checks none (D190); SubSource and Jimaku have none.
            sources.length > 1 || sources[0] === "subSource" || sources[0] === "jimaku"
              ? null
              : sources[0] === "openSubtitles"
                ? openSubtitlesDownloads(openSubtitlesQuota)
                : (account?.downloads ?? null)
          }
          onCancel={() => setBestFor(null)}
          onAdd={(subtitles) => {
            const { group, season } = bestFor;
            setBestFor(null);
            void addBest(group, season, subtitles);
          }}
        />
      )}
      {packFor !== null && (
        <SeasonSubtitlesDialog
          season={packFor.season}
          subtitles={packFor.entries}
          title={`Add the pack to ${packFor.season.title}`}
          description="Each subtitle of the pack goes to the episode its name names; change it where needed. Language, forced and HI come from the service and the switches of the result; the name in the pack wins where it says forced or HI."
          onCancel={() => setPackFor(null)}
          onAdd={(groups) => {
            const { subtitle, season } = packFor;
            setPackFor(null);
            void addPack(subtitle, season, groups);
          }}
        />
      )}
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

/**
 * OpenSubtitles' downloads left today (D187), in the warning colour when few or none are left;
 * before it said them, the daily limit without an account, and why reading them failed (D189).
 */
function OpenSubtitlesQuotaLine({ quota, error }: { quota: OpenSubtitlesQuota | null; error: string | null }) {
  if (error !== null) {
    return (
      <span role="alert" className="ml-auto flex items-center gap-1 text-xs text-destructive">
        <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
        {error}
      </span>
    );
  }
  if (quota === null) {
    return <span className="ml-auto text-xs text-muted-foreground">{OPENSUBTITLES_QUOTA_UNKNOWN}</span>;
  }
  const { text, warn } = openSubtitlesQuotaText(quota);
  return (
    <span
      className={cn("ml-auto flex items-center gap-1 text-xs tabular-nums", warn ? "text-warning" : "text-muted-foreground")}
      title="OpenSubtitles’ downloads of the day; searching does not count"
    >
      {warn && <TriangleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />}
      {text}
    </span>
  );
}

/** Count, pages, cache, notes, the filter and the other titles SubDL matched (OpenSubtitles sends none). */
function ResultsHeader({
  result,
  service,
  counts,
  filter,
  fitLabel,
  onFilter,
  onRefresh,
  onOpenTitle,
  noResults,
  languages,
  onLanguage,
}: {
  result: SubdlResult;
  /** Who answered: one service or several (D190, D196). */
  service: string;
  counts: Record<ResultFilter, number>;
  filter: ResultFilter;
  /** The name of the "fits" filter; `null` hides it (a search without a file or season). */
  fitLabel: string | null;
  onFilter: (filter: ResultFilter) => void;
  onRefresh: () => void;
  onOpenTitle: (title: SubdlTitle) => void;
  /** Which searched languages have no result (D225); `null` when each has one. */
  noResults: string | null;
  /** The languages of the results for the quick filter, with their counts (W7). */
  languages: { code: string; name: string; count: number; on: boolean }[];
  onLanguage: (code: string) => void;
}) {
  const more = result.totalPages > result.pagesLoaded;
  // Nothing was listed for any title (Jimaku, a season no title names): all are offered (D242).
  const open = result.pagesLoaded === 0;
  const shown = open ? undefined : result.titles[0];
  const others = open ? result.titles : result.titles.slice(1);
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
          <Button
            size="sm"
            variant="ghost"
            className="h-7 px-2 text-xs"
            onClick={onRefresh}
            title={`Ask ${service} again`}
          >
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
      {noResults !== null && (
        <p className="flex items-center gap-1.5 text-xs text-muted-foreground">
          <Info className="h-3.5 w-3.5 shrink-0 text-primary" aria-hidden />
          {noResults}
        </p>
      )}
      {others.length > 0 && (
        <div className="flex flex-wrap items-center gap-1.5">
          <span className="text-xs text-muted-foreground">
            {open
              ? `${sourceName(others[0].source)} found:`
              : `${sourceName(result.titles[0].source)} found ${result.titles.length} titles; the results are for the first.`}
          </span>
          {others.slice(0, 7).map((title) => (
            <button
              key={`${title.source}-${title.sdId}`}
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
        <div className="flex flex-wrap items-center gap-x-4 gap-y-1.5">
          {/* Filter chips like Main's file list (G25, D208): exactly one is active. */}
          <div role="group" aria-label="Show" className="flex flex-wrap gap-1">
            {FILTERS.filter((f) => f.id !== "fits" || fitLabel !== null).map((f) => (
              <FilterChip key={f.id} active={filter === f.id} count={counts[f.id]} onClick={() => onFilter(f.id)}>
                {f.id === "fits" ? fitLabel : f.label}
              </FilterChip>
            ))}
          </div>
          {/* Languages to show, several at once (W7, D208); none on shows all. Only with more than one. */}
          {languages.length > 1 && (
            <div role="group" aria-label="Languages shown" className="flex flex-wrap items-center gap-1">
              {languages.map((language) => (
                <ToggleChip
                  key={language.code || "none"}
                  on={language.on}
                  title={language.name}
                  onClick={() => onLanguage(language.code)}
                >
                  {language.code || "?"}
                  <span className="tabular-nums opacity-70">{language.count}</span>
                </ToggleChip>
              ))}
            </div>
          )}
        </div>
      )}
    </div>
  );
}
