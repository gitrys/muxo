import type {
  HintSource,
  OptionalToolStatus_Serialize,
  MissingLanguage,
  OnlineSource,
  OpenSubtitlesQuota_Serialize as OpenSubtitlesQuota,
  Saved_Serialize as Saved,
  SubdlAccount_Serialize as SubdlAccount,
  SubdlQuota,
  SubdlFile_Serialize as SubdlFile,
  SubdlLanguageGroup_Serialize as SubdlGroup,
  SubdlQuery_Deserialize as SubdlQuery,
  SubdlResult_Serialize as SubdlResult,
  SubdlSubtitle_Serialize as SubdlSubtitle,
  SubdlType,
} from "@/bindings";

/**
 * The Online subtitles tab (D71) without React: the search form and what it sends, the result
 * filter and the texts of the rows. The backend checks every query again.
 */

export interface SearchForm {
  /** A title, `tmdb:ID` or an IMDb id (`tt…`). */
  text: string;
  type: SubdlType;
  year: string;
  season: string;
  episode: string;
}

export const EMPTY_FORM: SearchForm = { text: "", type: "movie", year: "", season: "", episode: "" };

const MAX_LANGUAGES = 10;

/** The form for a listed file, from the search the backend proposes for it. */
export function formOf(file: SubdlFile): SearchForm {
  const query = file.query;
  return {
    text: file.searchText,
    type: query.type ?? "movie",
    year: query.year?.toString() ?? "",
    season: query.season?.toString() ?? "",
    episode: query.episode?.toString() ?? "",
  };
}

/**
 * The search for a season (D169): the one of its first listed episode without the episode, with
 * the languages the rules want for any of them; `null` without episodes.
 */
export function seasonSearch(episodes: readonly SubdlFile[]): { form: SearchForm; query: SubdlQuery } | null {
  if (episodes.length === 0) return null;
  const first = episodes[0];
  const languages: string[] = [];
  for (const episode of episodes) for (const code of episode.query.languages) if (!languages.includes(code)) languages.push(code);
  return {
    form: { ...formOf(first), episode: "" },
    query: { ...first.query, episode: null, languages: languages.slice(0, MAX_LANGUAGES) },
  };
}

export type SearchText = { tmdbId: number } | { imdbId: string } | { title: string };

/** "tmdb:257211" searches by TMDB id, "tt2361509" by IMDb id, anything else by name. */
export function parseSearchText(text: string): SearchText {
  const value = text.trim();
  const tmdb = /^tmdb:\s*(\d{1,10})$/i.exec(value);
  if (tmdb) {
    const id = Number(tmdb[1]);
    if (id > 0) return { tmdbId: id };
  }
  const imdb = /^(tt\d{1,10})$/i.exec(value);
  if (imdb) return { imdbId: imdb[1].toLowerCase() };
  return { title: value };
}

function toNumber(text: string): number | null {
  if (!/^\d+$/.test(text.trim())) return null;
  const n = Number(text);
  return Number.isSafeInteger(n) ? n : null;
}

/**
 * The query the form stands for, or `null` while the field is empty. A search by id sends no
 * year (the id is unambiguous); season and episode only go with "Series".
 */
export function queryOf(form: SearchForm, languages: readonly string[]): SubdlQuery | null {
  const parsed = parseSearchText(form.text);
  if ("title" in parsed && parsed.title === "") return null;
  const series = form.type === "tv";
  return {
    title: "title" in parsed ? parsed.title : null,
    tmdbId: "tmdbId" in parsed ? parsed.tmdbId : null,
    imdbId: "imdbId" in parsed ? parsed.imdbId : null,
    sdId: null,
    type: form.type,
    year: "title" in parsed ? toNumber(form.year) : null,
    season: series ? toNumber(form.season) : null,
    episode: series ? toNumber(form.episode) : null,
    languages: languages.slice(0, MAX_LANGUAGES),
  };
}

/** A language as SubDL takes it (two letters), upper case; `null` for anything else. */
export function languageCode(text: string): string | null {
  const code = text.trim().toUpperCase();
  return /^[A-Z]{2}$/.test(code) ? code : null;
}

export type ResultFilter = "all" | "fits" | "hi" | "nohi";

/** HI as the backend takes it from SubDL's flag and the hints (`suggested`, D89). */
function matches(subtitle: SubdlSubtitle, filter: ResultFilter): boolean {
  switch (filter) {
    case "all":
      return true;
    case "fits":
      return subtitle.fits;
    case "hi":
      return subtitle.suggested.hearingImpaired;
    case "nohi":
      return !subtitle.suggested.hearingImpaired;
  }
}

/** The groups with the subtitles that pass `filter`; groups left empty are dropped. */
export function filterGroups(groups: readonly SubdlGroup[], filter: ResultFilter): SubdlGroup[] {
  return groups
    .map((group) => ({ ...group, subtitles: group.subtitles.filter((s) => matches(s, filter)) }))
    .filter((group) => group.subtitles.length > 0);
}

export function filterCounts(groups: readonly SubdlGroup[]): Record<ResultFilter, number> {
  const all = groups.flatMap((g) => g.subtitles);
  return {
    all: all.length,
    fits: all.filter((s) => matches(s, "fits")).length,
    hi: all.filter((s) => matches(s, "hi")).length,
    nohi: all.filter((s) => matches(s, "nohi")).length,
  };
}

function pad(n: number): string {
  return n.toString().padStart(2, "0");
}

/** "S01E02", "S01 · E01–E10", "Season 1"; `null` for a film. */
export function episodeLabel(subtitle: SubdlSubtitle): string | null {
  const season = subtitle.season;
  if (season === null || season === 0) {
    return subtitle.fullSeason ? "Full season" : null;
  }
  if (subtitle.episodeFrom !== null && subtitle.episodeEnd !== null && subtitle.episodeFrom !== subtitle.episodeEnd) {
    return `S${pad(season)} · E${pad(subtitle.episodeFrom)}–E${pad(subtitle.episodeEnd)}`;
  }
  const episode = subtitle.episode ?? subtitle.episodeFrom;
  if (subtitle.fullSeason || episode === null || episode === 0) return `Season ${season}`;
  return `S${pad(season)}E${pad(episode)}`;
}

/** "Missing: EN · DE only forced"; `null` when nothing is missing. */
export function missingLabel(missing: readonly MissingLanguage[]): string | null {
  if (missing.length === 0) return null;
  return `Missing: ${missing.map((m) => (m.onlyForced ? `${m.code} only forced` : m.code)).join(" · ")}`;
}

/** The tooltip of the missing pill, with the languages' names. */
export function missingTitle(missing: readonly MissingLanguage[]): string {
  return missing
    .map((m) => (m.onlyForced ? `${m.name}: only forced subtitles` : `${m.name}: no subtitle`))
    .join(" · ");
}

const SOURCE_NAMES: Record<OnlineSource, string> = {
  subdl: "SubDL",
  openSubtitles: "OpenSubtitles",
  subSource: "SubSource",
  jimaku: "Jimaku",
};

/** The service in texts (D187). */
export function sourceName(source: OnlineSource): string {
  return SOURCE_NAMES[source];
}

/** Every service the tab can search, in the order of its menu and of a list from several (D194). */
export const ONLINE_SOURCES: readonly OnlineSource[] = ["subdl", "openSubtitles", "subSource", "jimaku"];

/** "SubDL", "SubDL and Jimaku", "SubDL, OpenSubtitles and Jimaku": the services in menu order. */
export function namesOf(sources: readonly OnlineSource[]): string {
  const names = ONLINE_SOURCES.filter((s) => sources.includes(s)).map(sourceName);
  if (names.length <= 1) return names[0] ?? "";
  return `${names.slice(0, -1).join(", ")} and ${names[names.length - 1]}`;
}

/**
 * "No results in German.": the searched languages without a result (D225); `null` when each has one, when
 * no language was named or when there are no results at all, which has a text of its own. `PT-BR` counts
 * for the searched `PT`, as in `mergeResults`. With pages left to load it says that this is not final.
 */
export function noResultsNote(
  result: SubdlResult,
  languages: readonly string[],
  nameOf: (code: string) => string,
): string | null {
  if (result.count === 0) return null;
  const found = new Set(result.groups.flatMap((g) => [g.code.toUpperCase(), g.code.split("-")[0].toUpperCase()]));
  const without = languages.filter((code) => !found.has(code.toUpperCase())).map(nameOf);
  if (without.length === 0) return null;
  const names = without.length === 1 ? without[0] : `${without.slice(0, -1).join(", ")} or ${without[without.length - 1]}`;
  const { pagesLoaded, totalPages } = result;
  return totalPages > pagesLoaded
    ? `No results in ${names} so far: ${pagesLoaded} of ${totalPages} pages are loaded.`
    : `No results in ${names}.`;
}

/** Whether a search asks for Japanese (or any language): only then is Jimaku worth asking among several (D196, D199). */
export function wantsJapanese(languages: readonly string[]): boolean {
  return languages.length === 0 || languages.some((l) => l.toUpperCase() === "JA");
}

/**
 * The answers of several services as one list (D190, D196): languages in the order of `languages` (as the
 * backend ranks them, `PT-BR` by `PT`), others in the order they came; in a language the results
 * that fit first, otherwise SubDL's before OpenSubtitles'. Counts and pages add up; a note or a
 * partial answer names its service; "from the cache" only when both came from it.
 */
export function mergeResults(results: readonly SubdlResult[], languages: readonly string[]): SubdlResult {
  const rank = (code: string) => {
    const primary = code.split("-")[0];
    const at = languages.findIndex((l) => l.toUpperCase() === code.toUpperCase() || l.toUpperCase() === primary.toUpperCase());
    return at === -1 ? languages.length : at;
  };
  const groups: SubdlGroup[] = [];
  for (const result of results) {
    for (const group of result.groups) {
      const known = groups.find((g) => g.code === group.code);
      if (known) known.subtitles = [...known.subtitles, ...group.subtitles];
      else groups.push({ ...group, subtitles: [...group.subtitles] });
    }
  }
  for (const group of groups) {
    group.subtitles = [...group.subtitles.filter((s) => s.fits), ...group.subtitles.filter((s) => !s.fits)];
  }
  // Array.prototype.sort is stable: groups of one rank keep the order they came in.
  groups.sort((a, b) => rank(a.code) - rank(b.code));
  const named = (pick: (r: SubdlResult) => string | null) => {
    const parts = results.flatMap((r) => {
      const text = pick(r);
      return text ? [`${sourceName(r.source)}: ${text}`] : [];
    });
    return parts.length > 0 ? parts.join(" · ") : null;
  };
  const cached = results.map((r) => r.cachedAtMs);
  const subdl = results.find((r) => r.source === "subdl");
  return {
    source: results[0]?.source ?? "subdl",
    titles: results.flatMap((r) => r.titles),
    groups,
    count: results.reduce((sum, r) => sum + r.count, 0),
    totalPages: results.reduce((sum, r) => sum + r.totalPages, 0),
    pagesLoaded: results.reduce((sum, r) => sum + r.pagesLoaded, 0),
    partial: named((r) => r.partial),
    cachedAtMs: cached.length > 0 && cached.every((at) => at !== null) ? Math.min(...cached) : null,
    note: named((r) => r.note),
    requestsUsed: results.reduce((sum, r) => sum + r.requestsUsed, 0),
    account: subdl?.account ?? null,
  };
}

/** Where a hint was found; `service`: who sent the result (a SubDL archive, an OpenSubtitles file). */
export function hintSourceText(source: HintSource, service: OnlineSource = "subdl"): string {
  switch (source) {
    case "note":
      return "the uploader’s note";
    case "release":
      return "the release name";
    case "file":
      return service === "openSubtitles"
        ? "the file name on OpenSubtitles"
        : service === "subSource"
          ? "the file name on SubSource"
          : service === "jimaku"
            ? "the file name on Jimaku"
            : "SubDL’s archive name";
  }
}

/** "Fetched 14:02 · no request used" for a cached result. */
export function cachedText(cachedAtMs: number, now: Date = new Date()): string {
  const at = new Date(cachedAtMs);
  const sameDay = at.toDateString() === now.toDateString();
  const time = at.toLocaleTimeString(undefined, { hour: "2-digit", minute: "2-digit" });
  return `From the cache, fetched ${sameDay ? time : `${at.toLocaleDateString()} ${time}`}`;
}

// --- Download (D72) -----------------------------------------------------------------------

/** Forced and HI to start the download with: what the backend suggests (D89). */
export function initialFlags(subtitle: SubdlSubtitle): { forced: boolean; hearingImpaired: boolean } {
  return { ...subtitle.suggested };
}

/**
 * Why a download cannot start, or `null`. `covers`: in a search for a season, the listed episodes
 * the result covers (D169); it goes to one episode only, so a pack for several waits.
 */
export function downloadBlocked(
  file: SubdlFile | null,
  hasKey: boolean,
  covers: readonly string[] | null = null,
  service = "SubDL",
): string | null {
  if (!hasKey) return `Add your ${service} API key in Settings first`;
  if (covers !== null && covers.length === 0) return "It is for none of the listed episodes";
  if (covers !== null && covers.length > 1) {
    return `It covers ${covers.length} listed episodes: choose one episode on the left to take it for that one`;
  }
  if (file === null) return "Choose the file on the left the subtitle is for";
  return null;
}

/** Why a RAR or 7z file from Jimaku cannot be taken without a recent 7-Zip (D198, D204). */
export const NEEDS_SEVEN_ZIP = "Needs 7-Zip 25.00 or newer, which opens RAR and 7z archives";

/**
 * Whether 7-Zip may open archives from Jimaku: found and not too old (D198, D204); `null` while
 * the tools are not known yet.
 */
export function sevenZipUsable(sevenZip: Pick<OptionalToolStatus_Serialize, "state" | "tooOld"> | null): boolean | null {
  return sevenZip === null ? null : sevenZip.state.kind === "found" && !sevenZip.tooOld;
}

/** Whether this result is a Jimaku file in a RAR or 7z archive, which Muxo opens with 7-Zip (D197). */
export function needsSevenZip(subtitle: Pick<SubdlSubtitle, "source" | "archiveName">): boolean {
  return subtitle.source === "jimaku" && /\.(rar|7z)$/i.test(subtitle.archiveName);
}

/**
 * Why "Add" and "Export…" of a result cannot start, or `null` each. A pack in a search for a
 * season (`covers` with several listed episodes) is added to them through the season dialog
 * (D169 addendum); exporting it takes one episode, so that waits for a search for one.
 */
export function actionsBlocked(
  file: SubdlFile | null,
  hasKey: boolean,
  covers: readonly string[] | null,
  service = "SubDL",
): { add: string | null; export: string | null } {
  const one = downloadBlocked(file, hasKey, covers, service);
  if (covers === null || covers.length < 2) return { add: one, export: one };
  return { add: hasKey ? null : downloadBlocked(null, false, null, service), export: one };
}

/** A pack's subtitles as the season dialog assigned them: one take per entry, in episode order. */
export function packTakes(groups: readonly { path: string; files: readonly string[] }[]): { path: string; entry: string }[] {
  return groups.flatMap((group) => group.files.map((entry) => ({ path: group.path, entry })));
}

/**
 * The one toast after adding a pack or the best result per episode (D169 addendum) instead of
 * one per episode: what was added to how many episodes, what was left out and why (episodes with
 * the same reason together), which wait for a choice in the details, and where Cancel stopped.
 */
export function packSummary(
  title: string,
  added: readonly string[],
  failed: readonly { episode: string; message: string }[],
  stopped: { done: number; total: number } | null,
  choose: readonly string[] = [],
): { text: string; tone: "info" | "warning" } {
  const episodes = new Set(added).size;
  const parts = [
    added.length === 0
      ? `No subtitle was added to ${title}.`
      : `Added ${added.length} subtitle${added.length === 1 ? "" : "s"} to ${episodes} episode${episodes === 1 ? "" : "s"} of ${title}.`,
  ];
  const reasons = new Map<string, string[]>();
  for (const f of failed) {
    const reason = f.message.replace(/\.$/, "");
    reasons.set(reason, [...(reasons.get(reason) ?? []), f.episode]);
  }
  if (reasons.size > 0) {
    parts.push(`Left out: ${[...reasons].map(([reason, list]) => `${list.join(", ")} (${reason})`).join("; ")}.`);
  }
  if (choose.length > 0) parts.push(`Choose the subtitle in the details for ${choose.join(", ")}.`);
  if (stopped !== null) parts.push(`Stopped after ${stopped.done} of ${stopped.total}.`);
  const warn = failed.length > 0 || choose.length > 0 || stopped !== null;
  return { text: parts.join(" "), tone: warn ? "warning" : "info" };
}

// --- Best result per episode (D169 addendum) ----------------------------------------------

/**
 * The results of one language that are for this one listed episode only, best first: made for
 * its release, then a full subtitle before a forced one, then HI as the rules want (`sdh`: only an
 * SDH slot wants the language), then SubDL's order.
 */
export function bestCandidates(subtitles: readonly SubdlSubtitle[], path: string, sdh: boolean): SubdlSubtitle[] {
  const rank = (s: SubdlSubtitle) => [
    s.fitsPaths.includes(path) ? 0 : 1,
    s.suggested.forced ? 1 : 0,
    s.suggested.hearingImpaired === sdh ? 0 : 1,
  ];
  return subtitles
    .map((subtitle, order) => ({ subtitle, order, rank: rank(subtitle) }))
    .filter(({ subtitle }) => subtitle.covers.length === 1 && subtitle.covers[0] === path)
    .sort((a, b) => a.rank[0] - b.rank[0] || a.rank[1] - b.rank[1] || a.rank[2] - b.rank[2] || a.order - b.order)
    .map(({ subtitle }) => subtitle);
}

/** An episode of the season in the dialog for the best result per episode. */
export interface EpisodeChoice {
  path: string;
  label: string;
  locked: boolean;
  /** The rules want this language and the episode lacks it. */
  missing: boolean;
  candidates: SubdlSubtitle[];
  /** The link of the result chosen at the start: the best one where the language is missing. */
  chosen: string | null;
}

/**
 * The episodes with their results of `group`'s language, best first; preset only where the
 * language is missing and the episode is not being written.
 */
export function episodeChoices(
  episodes: readonly { path: string; label: string; locked: boolean }[],
  files: ReadonlyMap<string, SubdlFile>,
  group: SubdlGroup,
): EpisodeChoice[] {
  return episodes.map((episode) => {
    const wanted = files.get(episode.path)?.missing.find((m) => m.code === group.code);
    const candidates = bestCandidates(group.subtitles, episode.path, wanted?.sdh ?? false);
    const start = !episode.locked && wanted !== undefined && candidates.length > 0 ? candidates[0].url : null;
    return { ...episode, missing: wanted !== undefined, candidates, chosen: start };
  });
}

/** "3 downloads · 42 left today", or without the quota when SubDL gives none. */
export function downloadsText(count: number, downloads: SubdlQuota | null): string {
  const what = `${count} download${count === 1 ? "" : "s"}`;
  return downloads === null ? what : `${what} · ${downloads.remaining.toLocaleString("en-US")} left today`;
}

/** Why the chosen downloads cannot start: more than SubDL has left today; `null` when they fit or it gives no quota. */
export function quotaBlocked(count: number, downloads: SubdlQuota | null): string | null {
  if (downloads === null || count <= downloads.remaining) return null;
  const left = downloads.remaining;
  return `Only ${left} download${left === 1 ? "" : "s"} left today: leave some episodes out`;
}

/**
 * The listed file a result is downloaded for: the file searched for, or in a search for a season
 * the one listed episode it covers (D169).
 */
export function targetFile(
  subtitle: SubdlSubtitle,
  searched: SubdlFile | null,
  season: boolean,
  files: ReadonlyMap<string, SubdlFile>,
): SubdlFile | null {
  if (!season) return searched;
  return subtitle.covers.length === 1 ? (files.get(subtitle.covers[0]) ?? null) : null;
}

/** In a search for a season: "3 listed", or "not listed" for a result for none of them (D169). */
export function coverText(subtitle: SubdlSubtitle): string {
  return subtitle.covers.length === 0 ? "not listed" : `${subtitle.covers.length} listed`;
}

/** "Added Film.de.srt to Film.mkv." / "Saved Film.de.srt.", with what the archive's name changed. */
export function savedText(saved: Saved, added: boolean, videoName: string): string {
  const what = added ? `Added ${saved.fileName} to ${videoName}.` : `Exported ${saved.fileName}.`;
  if (!saved.byFileName) return what;
  const flags = [saved.forced && "forced", saved.hearingImpaired && "HI"].filter(Boolean).join(" and ");
  return flags
    ? `${what} Taken as ${flags}, as its name in the archive says.`
    : `${what} Taken without forced and HI, as its name in the archive says.`;
}

function quotaPart(label: string, quota: SubdlQuota): string {
  return `${label} ${quota.today.toLocaleString("en-US")} / ${quota.limit.toLocaleString("en-US")}`;
}

/** "empty": nothing left; "low": 90 % or more used; else "ok". */
export function quotaLevel(quota: SubdlQuota): "ok" | "low" | "empty" {
  if (quota.remaining <= 0) return "empty";
  if (quota.limit > 0 && quota.today >= quota.limit * 0.9) return "low";
  return "ok";
}

/**
 * OpenSubtitles' downloads in the form of SubDL's quota, for the season dialog's count (D187);
 * `null` when OpenSubtitles did not say how many are left.
 */
export function openSubtitlesDownloads(quota: OpenSubtitlesQuota | null): SubdlQuota | null {
  if (quota?.remaining == null) return null;
  const limit = quota.allowed ?? quota.remaining;
  return { today: Math.max(0, limit - quota.remaining), limit, remaining: quota.remaining };
}

/** What the quota line says before OpenSubtitles gave the downloads left: it only does with a download or an account (D189). */
export const OPENSUBTITLES_QUOTA_UNKNOWN =
  "Without an account up to 5 downloads a day; the count left shows after the first download";

/** "Downloads left today 17 / 20 · account me · resets 21:00", and whether to warn (D187). */
export function openSubtitlesQuotaText(quota: OpenSubtitlesQuota): { text: string; warn: boolean } {
  const parts: string[] = [];
  if (quota.remaining !== null) {
    const of = quota.allowed !== null ? ` / ${quota.allowed.toLocaleString("en-US")}` : "";
    parts.push(`Downloads left today ${quota.remaining.toLocaleString("en-US")}${of}`);
  }
  parts.push(quota.username !== null ? `account ${quota.username}${quota.vip ? " (VIP)" : ""}` : "without an account");
  const reset = quota.resetAt ? new Date(quota.resetAt) : null;
  if (reset && !Number.isNaN(reset.getTime())) {
    parts.push(`resets ${reset.toLocaleTimeString(undefined, { hour: "2-digit", minute: "2-digit" })}`);
  }
  const warn =
    quota.remaining !== null && (quota.remaining <= 0 || (quota.allowed !== null && quota.remaining <= quota.allowed * 0.1));
  return { text: parts.join(" · "), warn };
}

/** "Requests 12 / 2,000 · Downloads 3 / 50 · resets 01:00", and whether to warn. */
export function quotaText(account: SubdlAccount): { text: string; warn: boolean } {
  const parts = [quotaPart("Requests", account.requests)];
  if (account.downloads) parts.push(quotaPart("Downloads", account.downloads));
  const reset = account.resetAt ? new Date(account.resetAt) : null;
  if (reset && !Number.isNaN(reset.getTime())) {
    parts.push(`resets ${reset.toLocaleTimeString(undefined, { hour: "2-digit", minute: "2-digit" })}`);
  }
  const levels = [account.requests, ...(account.downloads ? [account.downloads] : [])].map(quotaLevel);
  return { text: parts.join(" · "), warn: levels.some((level) => level !== "ok") };
}

// --- Results table (D73) ------------------------------------------------------------------

export interface ResultColumns {
  /** "Same release": only when the search was for a listed file or season. */
  fit: boolean;
  episode: boolean;
  /** A search for a season: the Episode column also says how many listed episodes a result covers. */
  listed: boolean;
  fps: boolean;
  /** The uploader's note. */
  note: boolean;
  /** Row download buttons: only when the search was for a listed file or season. */
  actions: boolean;
  /** The service of each result: only in a list from both (D190). */
  source: boolean;
}

/**
 * The optional columns from *all* results of a search, so a filter never moves a column:
 * Episode, FPS and Note only when a result has a value, Fit and the buttons only with a file or
 * season. A search for a season always shows Episode, with what each result covers (D169).
 */
export function resultColumns(groups: readonly SubdlGroup[], withFile: boolean, season = false): ResultColumns {
  const all = groups.flatMap((g) => g.subtitles);
  return {
    source: new Set(all.map((s) => s.source)).size > 1,
    fit: withFile || season,
    episode: season || all.some((s) => episodeLabel(s) !== null),
    listed: season,
    fps: all.some((s) => Boolean(s.fps)),
    note: all.some((s) => Boolean(s.comment?.trim())),
    actions: withFile || season,
  };
}

/** "Movie · 41 subtitles" next to the title; SubDL's type when it gives one. */
export function titleLine(type: SubdlType | null, count: number): string {
  const kind = type === "tv" ? "Series" : type === "movie" ? "Movie" : null;
  const subtitles = `${count} subtitle${count === 1 ? "" : "s"}`;
  return kind ? `${kind} · ${subtitles}` : subtitles;
}

/**
 * The files the Online subtitles list shows (W5, D208): with `onlyMissing` those that lack a
 * subtitle the rules want, plus `keep` (the file or season being searched, so it does not vanish
 * once its subtitle is added); else all of them.
 */
export function listedForSearch<T extends { path: string; missing: readonly unknown[] }>(
  files: readonly T[],
  onlyMissing: boolean,
  keep: ReadonlySet<string>,
): T[] {
  return onlyMissing ? files.filter((f) => f.missing.length > 0 || keep.has(f.path)) : [...files];
}
