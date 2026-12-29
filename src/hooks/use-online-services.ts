import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  commands,
  type KeyState,
  type OnlineSource,
  type OpenSubtitlesQuota_Serialize as OpenSubtitlesQuota,
  type SubdlAccount_Serialize as SubdlAccount,
} from "@/bindings";
import { messageOf, unwrap } from "@/lib/backend";
import { ONLINE_SOURCES } from "@/lib/subdl";
import { useOnlineKey } from "./use-online-key";
import { useOnlineSubtitlesSetting } from "./use-online-subtitles-setting";

/** The services searched before the setting was read, and when it holds none. */
const DEFAULT_SOURCES: readonly OnlineSource[] = ["subdl"];

/** OpenSubtitles' downloads left (D187): `value` null until it said, `error` why not (D189). */
interface OpenSubtitlesDownloads {
  /** Asked for once. */
  read: boolean;
  value: OpenSubtitlesQuota | null;
  error: string | null;
}

/**
 * The services of the Online subtitles tab: which are searched (ticked in the tab and kept across
 * starts, D187, D199), which have a key, and what is left of their daily quotas (D72, D189).
 * `active`: the tab is shown; keys and quotas are read again then.
 */
export function useOnlineServices(active: boolean) {
  const setting = useOnlineSubtitlesSetting();
  const stored = setting.value?.sources;
  // In `useMemo`: a fresh array read after other hooks stops the React Compiler (D196).
  const sources = useMemo(() => (stored === undefined || stored.length === 0 ? DEFAULT_SOURCES : stored), [stored]);

  const subdl = useOnlineKey("subdl", active);
  const openSubtitles = useOnlineKey("openSubtitles", active);
  const subSource = useOnlineKey("subSource", active);
  const jimaku = useOnlineKey("jimaku", active);
  const keyStates: Record<OnlineSource, KeyState | null> = {
    subdl: subdl.status?.state ?? null,
    openSubtitles: openSubtitles.status?.state ?? null,
    subSource: subSource.status?.state ?? null,
    jimaku: jimaku.status?.state ?? null,
  };
  /** Whether a service has a key; while its status is read, a search is tried (the backend says so). */
  const keyed = (of: OnlineSource) => keyStates[of] !== "none";
  /** Whether a service has a key for sure. */
  const hasKeyOf = (of: OnlineSource) => keyStates[of] !== null && keyStates[of] !== "none";
  /** `keyed` as of now, for a callback that must keep its identity. */
  const keyedNow = useRef<(of: OnlineSource) => boolean>(() => true);
  useEffect(() => {
    keyedNow.current = keyed;
  });

  /** SubDL's daily quotas of the account; `null` until read or when SubDL does not give them. */
  const [account, setAccount] = useState<SubdlAccount | null>(null);
  const [openSubtitlesQuota, setOpenSubtitlesQuota] = useState<OpenSubtitlesDownloads>({
    read: false,
    value: null,
    error: null,
  });
  const refreshSubdlAccount = useCallback(() => {
    unwrap(() => commands.subdlAccount(), "The SubDL quota could not be read")
      .then(setAccount)
      .catch(() => setAccount(null));
  }, []);
  const refreshOpenSubtitlesQuota = useCallback(() => {
    unwrap(() => commands.opensubtitlesAccount(), "The OpenSubtitles downloads could not be read").then(
      (value) => setOpenSubtitlesQuota({ read: true, value, error: null }),
      (e: unknown) => setOpenSubtitlesQuota({ read: true, value: null, error: messageOf(e) }),
    );
  }, []);
  // Read when the tab is shown with a key; searches then count up in it, downloads read it anew.
  const hasSubdlKey = hasKeyOf("subdl");
  useEffect(() => {
    if (active && hasSubdlKey) refreshSubdlAccount();
  }, [active, hasSubdlKey, refreshSubdlAccount]);
  const hasOpenSubtitlesKey = hasKeyOf("openSubtitles");
  useEffect(() => {
    if (active && hasOpenSubtitlesKey) refreshOpenSubtitlesQuota();
  }, [active, hasOpenSubtitlesKey, refreshOpenSubtitlesQuota]);

  return {
    /** The setting itself: `change`, `busy`, `error`. */
    setting,
    sources,
    keyStates,
    keyed,
    keyedNow,
    hasKeyOf,
    /** The first service searched that lacks its key, for the hint with the way to its settings. */
    missingKey: ONLINE_SOURCES.find((s) => sources.includes(s) && keyStates[s] === "none") ?? null,
    /** A search can be tried. */
    canSearch: sources.some(keyed),
    /** One of the services searched has a key for sure. */
    hasKey: sources.some(hasKeyOf),
    account,
    setAccount,
    openSubtitlesQuota,
    /** After a download: the quotas of the services searched (D190); SubSource and Jimaku count none. */
    refreshAccount: () => {
      if (sources.includes("subdl")) refreshSubdlAccount();
      if (sources.includes("openSubtitles")) refreshOpenSubtitlesQuota();
    },
  };
}
