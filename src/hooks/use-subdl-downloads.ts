import { useCallback, useRef, useState } from "react";
import { save } from "@tauri-apps/plugin-dialog";
import {
  commands,
  type ArchiveEntry,
  type Saved_Serialize as Saved,
  type SubdlFile_Serialize as SubdlFile,
  type SubdlSubtitle_Serialize as SubdlSubtitle,
  type TakeMode,
} from "@/bindings";
import { messageOf, unwrap } from "@/lib/backend";
import { initialFlags, savedText } from "@/lib/subdl";
import { showToast } from "@/lib/toasts";

export type DownloadPhase =
  | { kind: "idle" }
  /** `progress`: adding a pack to its episodes, how many of them are through (D169 addendum). */
  | { kind: "working"; mode: TakeMode; progress?: { done: number; total: number } }
  | { kind: "choose"; mode: TakeMode; entries: ArchiveEntry[] }
  | { kind: "error"; mode: TakeMode; message: string }
  | { kind: "done"; mode: TakeMode; saved: Saved }
  /** A pack added to episodes of a season; the toast tells the details. */
  | { kind: "packed"; mode: TakeMode; added: number; total: number };

/** What adding a pack gave: the episode of each subtitle added, the ones left out, where Cancel stopped. */
export interface PackOutcome {
  added: string[];
  failed: { path: string; message: string }[];
  stopped: { done: number; total: number } | null;
}

export interface DownloadFlags {
  forced: boolean;
  hearingImpaired: boolean;
}

interface Entry {
  /** Set once the user changed a switch; until then the hints decide. */
  flags?: DownloadFlags;
  phase: DownloadPhase;
}

/** Per scope, then per result link. */
type State = Record<string, Record<string, Entry>>;

const IDLE: DownloadPhase = { kind: "idle" };
const NONE: Record<string, Entry> = {};

/**
 * Downloads of the shown search (D72, D73), per result link, shared by the row buttons and the
 * details: the forced/HI switches and where the download stands. `scope` names the search and
 * its file; a new scope starts afresh. Each scope keeps its own entries, so a late answer for an
 * older search lands there and never touches the shown one (only searches with a download or a
 * changed switch leave an entry, a few bytes each).
 * `fileOf`: the listed file a result goes to, or `null` (the searched file; in a search for a
 * season the one episode the result covers, D169).
 * `onDownloaded`: an archive came from SubDL (one of the daily downloads).
 */
export function useSubdlDownloads(
  scope: string,
  fileOf: (subtitle: SubdlSubtitle) => SubdlFile | null,
  onDownloaded: () => void,
) {
  const [state, setState] = useState<State>({});
  const entries = state[scope] ?? NONE;
  /** Links of packs whose adding was cancelled; checked before each next subtitle. */
  const stops = useRef(new Set<string>());

  const update = useCallback(
    (at: string, url: string, change: (entry: Entry) => Entry) =>
      setState((prev) => {
        const base = prev[at] ?? NONE;
        return { ...prev, [at]: { ...base, [url]: change(base[url] ?? { phase: IDLE }) } };
      }),
    [],
  );

  const phaseOf = (url: string): DownloadPhase => entries[url]?.phase ?? IDLE;
  const flagsOf = (subtitle: SubdlSubtitle): DownloadFlags => entries[subtitle.url]?.flags ?? initialFlags(subtitle);

  const setFlags = (subtitle: SubdlSubtitle, flags: DownloadFlags) =>
    update(scope, subtitle.url, (entry) => ({ ...entry, flags }));

  const setPhase = (at: string, url: string, phase: DownloadPhase) => update(at, url, (entry) => ({ ...entry, phase }));

  /**
   * Takes `entry` of the archive already fetched for `subtitle`: "Export…" asks where in a save
   * dialog that starts next to the video (D96), a cancelled dialog takes nothing; "Add to file"
   * needs no place, only Muxo's copy stays.
   */
  const take = async (subtitle: SubdlSubtitle, mode: TakeMode, entry: string): Promise<DownloadPhase["kind"]> => {
    const target = fileOf(subtitle);
    if (target === null) return "idle";
    const at = scope;
    const flags = flagsOf(subtitle);
    const request = {
      path: target.path,
      url: subtitle.url,
      entry,
      language: subtitle.language,
      forced: flags.forced,
      hearingImpaired: flags.hearingImpaired,
      mode,
      target: null as string | null,
    };
    setPhase(at, subtitle.url, { kind: "working", mode });
    try {
      let place: string | null = null;
      if (mode === "saveOnly") {
        const offered = await unwrap(() => commands.subdlExportPlace(request), "The subtitle could not be exported");
        place = await save({
          title: "Export subtitle",
          defaultPath: offered.path,
          filters: [{ name: "Subtitle", extensions: [offered.extension] }],
        });
        if (place === null) {
          setPhase(at, subtitle.url, IDLE);
          return "idle";
        }
      }
      const taking = { ...request, target: place };
      const saved = await unwrap(() => commands.subdlTake(taking), "The subtitle could not be taken");
      setPhase(at, subtitle.url, { kind: "done", mode, saved });
      const exported = saved.path;
      showToast(
        savedText(saved, mode === "addToFile", target.name),
        "info",
        exported === null
          ? undefined
          : {
              label: "Show in folder",
              run: () => {
                void commands.revealDownloadedSubtitle(exported).then((result) => {
                  if (result.status === "error") showToast(result.error.message, "warning");
                });
              },
            },
      );
      return "done";
    } catch (e: unknown) {
      setPhase(at, subtitle.url, { kind: "error", mode, message: messageOf(e) });
      return "error";
    }
  };

  /**
   * Fetches the archive and takes the subtitle Muxo suggests; with several and none fitting the
   * file's episode, the user chooses ("choose"). Nothing starts while this result is busy.
   */
  const run = async (subtitle: SubdlSubtitle, mode: TakeMode): Promise<DownloadPhase["kind"]> => {
    const target = fileOf(subtitle);
    if (target === null || phaseOf(subtitle.url).kind === "working") return "idle";
    const at = scope;
    setPhase(at, subtitle.url, { kind: "working", mode });
    try {
      const downloaded = await unwrap(
        () => commands.subdlDownload(subtitle.url, target.path),
        "The subtitle could not be downloaded",
      );
      if (downloaded.downloaded) onDownloaded();
      if (downloaded.suggested !== null) return await take(subtitle, mode, downloaded.suggested);
      setPhase(at, subtitle.url, { kind: "choose", mode, entries: downloaded.entries });
      return "choose";
    } catch (e: unknown) {
      setPhase(at, subtitle.url, { kind: "error", mode, message: messageOf(e) });
      return "error";
    }
  };

  const cancel = (subtitle: SubdlSubtitle) => setPhase(scope, subtitle.url, IDLE);

  /**
   * Fetches the archive of a pack for the season dialog (D169 addendum): the names of its
   * subtitles, or `null` when that failed (its phase says why) or it is busy.
   */
  const fetchPack = async (subtitle: SubdlSubtitle): Promise<string[] | null> => {
    if (phaseOf(subtitle.url).kind === "working") return null;
    const at = scope;
    setPhase(at, subtitle.url, { kind: "working", mode: "addToFile" });
    try {
      const downloaded = await unwrap(() => commands.subdlDownload(subtitle.url, null), "The subtitle could not be downloaded");
      if (downloaded.downloaded) onDownloaded();
      setPhase(at, subtitle.url, IDLE);
      return downloaded.entries.map((e) => e.name);
    } catch (e: unknown) {
      setPhase(at, subtitle.url, { kind: "error", mode: "addToFile", message: messageOf(e) });
      return null;
    }
  };

  /**
   * Adds the subtitles of a fetched pack to the episodes the dialog chose, one after the other:
   * one that fails is left out and the rest goes on; `stopPack` stops before the next one.
   */
  const addPack = async (subtitle: SubdlSubtitle, takes: readonly { path: string; entry: string }[]): Promise<PackOutcome> => {
    const at = scope;
    const flags = flagsOf(subtitle);
    const total = takes.length;
    const outcome: PackOutcome = { added: [], failed: [], stopped: null };
    stops.current.delete(subtitle.url);
    for (const [done, { path, entry }] of takes.entries()) {
      if (stops.current.delete(subtitle.url)) {
        outcome.stopped = { done, total };
        break;
      }
      setPhase(at, subtitle.url, { kind: "working", mode: "addToFile", progress: { done, total } });
      const request = {
        path,
        url: subtitle.url,
        entry,
        language: subtitle.language,
        forced: flags.forced,
        hearingImpaired: flags.hearingImpaired,
        mode: "addToFile" as const,
        target: null,
      };
      try {
        await unwrap(() => commands.subdlTake(request), "The subtitle could not be taken");
        outcome.added.push(path);
      } catch (e: unknown) {
        outcome.failed.push({ path, message: messageOf(e) });
      }
    }
    stops.current.delete(subtitle.url);
    setPhase(at, subtitle.url, { kind: "packed", mode: "addToFile", added: outcome.added.length, total });
    return outcome;
  };

  /** Cancel while a pack is added: the subtitle being added finishes, the next ones are not. */
  const stopPack = (subtitle: SubdlSubtitle) => stops.current.add(subtitle.url);

  return { phaseOf, flagsOf, setFlags, run, take, cancel, fetchPack, addPack, stopPack };
}

export type SubdlDownloads = ReturnType<typeof useSubdlDownloads>;
