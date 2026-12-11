import { useCallback, useEffect, useState } from "react";
import { commands, type OpenSubtitlesQuota_Serialize } from "@/bindings";
import { messageOf, unwrap } from "@/lib/backend";
import { useOpenSubtitlesKey } from "./use-opensubtitles-key";
import { useSubdlKey } from "./use-subdl-key";
import { useJimakuKey } from "./use-jimaku-key";
import { useSubSourceKey } from "./use-subsource-key";

/**
 * The state of the activity center (D193) besides what the window already has: whether it is
 * open, the entries dismissed in this session (until Muxo restarts, no table), and, read each time
 * it opens, the keys of the subtitle services and the OpenSubtitles quota as last said, which costs
 * no request (`opensubtitles_quota`). It never opens by itself.
 */
export function useActivityCenter() {
  const [open, setOpen] = useState(false);
  const [dismissed, setDismissed] = useState<ReadonlySet<string>>(new Set());
  const [quota, setQuota] = useState<OpenSubtitlesQuota_Serialize | null>(null);
  const subdl = useSubdlKey(open);
  const opensubtitles = useOpenSubtitlesKey(open);
  const subsource = useSubSourceKey(open);
  const jimaku = useJimakuKey(open);

  // Read at start, so the quota warning can count, and again whenever the center opens.
  useEffect(() => {
    let current = true;
    unwrap(() => commands.opensubtitlesQuota(), "The OpenSubtitles downloads could not be read")
      .then((value) => {
        if (current) setQuota(value);
      })
      .catch((e: unknown) => console.warn(messageOf(e)));
    return () => {
      current = false;
    };
  }, [open]);

  // "Today" for the column Finished today: kept in state, so rendering stays pure; it moves on
  // each opening and every minute, so the column empties itself after midnight.
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    const timer = setInterval(() => setNow(Date.now()), 60_000);
    return () => clearInterval(timer);
  }, []);
  const changeOpen = useCallback((next: boolean) => {
    setOpen(next);
    if (next) setNow(Date.now());
  }, []);

  const dismiss = useCallback((key: string) => setDismissed((before) => new Set(before).add(key)), []);

  return {
    open,
    setOpen: changeOpen,
    dismissed,
    dismiss,
    quota,
    now,
    subdlKey: subdl.status?.state ?? null,
    opensubtitlesKey: opensubtitles.status?.state ?? null,
    subsourceKey: subsource.status?.state ?? null,
    jimakuKey: jimaku.status?.state ?? null,
  };
}
