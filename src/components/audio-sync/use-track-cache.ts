import { useEffect, useRef, useState } from "react";
import { commands, type Track_Serialize } from "@/bindings";
import { type TrackLoad } from "@/lib/audio-batch";
import { messageOf, unwrap } from "@/lib/backend";

type Loaded = { seq: number; tracks: Track_Serialize[] | null; error: string | null };

/** How many files have their tracks read at once: a season a few at a time, not all together (D150). */
const TRACK_READS = 3;

/**
 * The tracks of every file in `wanted` (path → seq), read by the backend a few at a time; a file
 * again when its seq changes (after it was replaced). Only the answer for the current seq counts.
 */
export function useTrackCache(wanted: ReadonlyMap<string, number>): (path: string | null) => TrackLoad {
  const [loaded, setLoaded] = useState<ReadonlyMap<string, Loaded>>(() => new Map());
  /** The seq last asked for per path, and the reads waiting for a free place. */
  const asked = useRef(new Map<string, number>());
  const queue = useRef<{ waiting: { path: string; seq: number }[]; reading: number }>({ waiting: [], reading: 0 });
  const wantedKey = JSON.stringify([...wanted]);
  useEffect(() => {
    const entries = JSON.parse(wantedKey) as [string, number][];
    const known = asked.current;
    const q = queue.current;
    for (const [path, seq] of entries) {
      if (known.get(path) === seq) continue;
      known.set(path, seq);
      q.waiting.push({ path, seq });
    }
    const pump = () => {
      while (q.reading < TRACK_READS) {
        const next = q.waiting.shift();
        if (next === undefined) return;
        if (known.get(next.path) !== next.seq) continue;
        q.reading += 1;
        const done = (tracks: Track_Serialize[] | null, error: string | null) => {
          q.reading -= 1;
          if (known.get(next.path) === next.seq) {
            setLoaded((before) => new Map(before).set(next.path, { seq: next.seq, tracks, error }));
          }
          pump();
        };
        unwrap(() => commands.audioTracks(next.path), "The tracks could not be read")
          .then((tracks) => done(tracks, null))
          .catch((e: unknown) => done(null, messageOf(e)));
      }
    };
    pump();
  }, [wantedKey]);
  return (path) => {
    if (path === null) return { loading: false, tracks: null, error: null };
    const fresh = loaded.get(path);
    if (fresh === undefined || fresh.seq !== (wanted.get(path) ?? 0)) return { loading: true, tracks: null, error: null };
    return { loading: false, tracks: fresh.tracks, error: fresh.error };
  };
}
