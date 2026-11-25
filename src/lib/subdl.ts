import type {
  HintSource,
  MissingLanguage,
  Saved_Serialize as Saved,
  SubdlAccount_Serialize as SubdlAccount,
  SubdlQuota,
  SubdlFile_Serialize as SubdlFile,
  SubdlLanguageGroup_Serialize as SubdlGroup,
  SubdlQuery_Deserialize as SubdlQuery,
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

/** SubDL's HI flag or a hint, unless a hint says it is without HI. */
export function isHearingImpaired(subtitle: SubdlSubtitle): boolean {
  if (subtitle.hints.noHi !== null) return false;
  return subtitle.hearingImpaired || subtitle.hints.hearingImpaired !== null;
}

function matches(subtitle: SubdlSubtitle, filter: ResultFilter): boolean {
  switch (filter) {
    case "all":
      return true;
    case "fits":
      return subtitle.fits;
    case "hi":
      return isHearingImpaired(subtitle);
    case "nohi":
      return !isHearingImpaired(subtitle);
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

export function hintSourceText(source: HintSource): string {
  switch (source) {
    case "note":
      return "the uploader’s note";
    case "release":
      return "the release name";
    case "file":
      return "SubDL’s archive name";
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

/** Forced and HI to start the download with: what the hints suggest. */
export function initialFlags(subtitle: SubdlSubtitle): { forced: boolean; hearingImpaired: boolean } {
  return { forced: subtitle.hints.forced !== null, hearingImpaired: isHearingImpaired(subtitle) };
}

/** Why a download cannot start, or `null`. */
export function downloadBlocked(file: SubdlFile | null, hasKey: boolean): string | null {
  if (!hasKey) return "Add your SubDL API key in Settings first";
  if (file === null) return "Choose the file on the left the subtitle is for";
  return null;
}

/** "Added Film.de.srt to Film.mkv." / "Saved Film.de.srt.", with what the archive's name changed. */
export function savedText(saved: Saved, added: boolean, videoName: string): string {
  const what = added ? `Added ${saved.fileName} to ${videoName}.` : `Saved ${saved.fileName}.`;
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

/** The account after a search that sent `requests` requests (no new `/me` needed for that). */
export function withRequests(account: SubdlAccount, requests: number): SubdlAccount {
  if (requests <= 0) return account;
  const today = account.requests.today + requests;
  return {
    ...account,
    requests: { ...account.requests, today, remaining: Math.max(0, account.requests.remaining - requests) },
  };
}

// --- Results table (D73) ------------------------------------------------------------------

export interface ResultColumns {
  /** "Same release": only when the search was for a listed file. */
  fit: boolean;
  episode: boolean;
  fps: boolean;
  /** The uploader's note. */
  note: boolean;
  /** Row download buttons: only when the search was for a listed file. */
  actions: boolean;
}

/**
 * The optional columns from *all* results of a search, so a filter never moves a column:
 * Episode, FPS and Note only when a result has a value, Fit and the buttons only with a file.
 */
export function resultColumns(groups: readonly SubdlGroup[], withFile: boolean): ResultColumns {
  const all = groups.flatMap((g) => g.subtitles);
  return {
    fit: withFile,
    episode: all.some((s) => episodeLabel(s) !== null),
    fps: all.some((s) => Boolean(s.fps)),
    note: all.some((s) => Boolean(s.comment?.trim())),
    actions: withFile,
  };
}

/** "Movie · 41 subtitles" next to the title; SubDL's type when it gives one. */
export function titleLine(type: SubdlType | null, count: number): string {
  const kind = type === "tv" ? "Series" : type === "movie" ? "Movie" : null;
  const subtitles = `${count} subtitle${count === 1 ? "" : "s"}`;
  return kind ? `${kind} · ${subtitles}` : subtitles;
}
