import { useEffect, useRef, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { commands, type Job_Serialize, type MergeTarget, type NewFileFolder } from "@/bindings";
import { useLanguageNames } from "@/components/original-language-picker";
import { keptIfEmpty, pickFilters, trackOptions, type Slot } from "@/lib/audio-sync";
import {
  dropGroup,
  emptyPair,
  factsOf,
  hasFiles,
  measuringNow,
  NOTHING_SHARED,
  pairingInput,
  wantsMeasuring,
  withFile,
  withoutGroup,
  withPairing,
  writingNow,
  type Pair,
  type PairFacts,
  type PairState,
  type Shared,
} from "@/lib/audio-batch";
import { messageOf, unwrap } from "@/lib/backend";
import { type BatchRow, type TrackPick } from "./audio-batch-list";
import { useOwnJobs } from "./use-own-jobs";
import { useTrackCache } from "./use-track-cache";

export type AudioPairs = ReturnType<typeof useAudioPairs>;

/**
 * The rows of Audio sync (D150) with what follows from them, and everything done to them: adding
 * files, choosing tracks, measuring and adding the tracks. The same for the list and the single view.
 */
export function useAudioPairs(jobs: readonly Job_Serialize[]) {
  const { names } = useLanguageNames();
  /** The rows of the list (D150); there is always one, the single view's before files are chosen. */
  const [pairs, setPairs] = useState<Pair[]>(() => [emptyPair(0)]);
  const nextId = useRef(1);
  /** The pairs as last shown, for pairing files added (in a handler, after the render). */
  const pairsNow = useRef(pairs);
  useEffect(() => {
    pairsNow.current = pairs;
  });
  /** One pairing at a time, so files added quickly one after the other pair with each other. */
  const pairing = useRef<Promise<void>>(Promise.resolve());
  /** "Measure all" is starting its jobs; a second click would start some twice. */
  const [startingAll, setStartingAll] = useState(false);
  /** "Add tracks to N files" is starting its jobs (D151). */
  const [startingWrite, setStartingWrite] = useState(false);
  /**
   * Language and name typed in the list for every row (D151; empty: each track's own) and the kind of
   * track every row measures with (D152; null: each file's default track).
   */
  const [shared, setShared] = useState<Shared>(NOTHING_SHARED);
  const [pickError, setPickError] = useState<string | null>(null);

  // The jobs of all rows; a reference replaced by "Replace source" has one track more: read anew.
  const jobOf = useOwnJobs(
    jobs,
    pairs.flatMap((p) => [p.state.align?.id, p.state.merge?.id].filter((id): id is number => id !== undefined)),
  );
  const wanted = new Map<string, number>();
  for (const p of pairs) {
    if (p.other !== null && !wanted.has(p.other)) wanted.set(p.other, 0);
    if (p.reference === null) continue;
    const merge = p.state.merge;
    const replaced = merge?.target === "replaceSource" && jobOf(merge.id)?.state === "succeeded" ? merge.id : 0;
    wanted.set(p.reference, Math.max(wanted.get(p.reference) ?? 0, replaced));
  }
  const tracksOf = useTrackCache(wanted);

  const rows: BatchRow[] = pairs.filter(hasFiles).map((p) => ({ pair: p, facts: factsOf(p, tracksOf, jobOf, names, shared) }));
  /** What follows from a pair as it is now, also one that is no row (yet). */
  const factsFor = (p: Pair) => factsOf(p, tracksOf, jobOf, names, shared);
  /** Changes the state of row `id`; a row gone meanwhile is left alone. */
  const patch = (id: number, change: (state: PairState) => Partial<PairState>) =>
    setPairs((before) => before.map((p) => (p.id === id ? { ...p, state: { ...p.state, ...change(p.state) } } : p)));
  /** The same for what was started with the files of `p`: a row with other files by now is left alone. */
  const patchFiles = (p: Pair, change: Partial<PairState>) =>
    setPairs((before) =>
      before.map((now) =>
        now.id === p.id && now.reference === p.reference && now.other === p.other
          ? { ...now, state: { ...now.state, ...change } }
          : now,
      ),
    );

  /**
   * Adds files to `slot`, or to the group with fewer files (D150), and pairs them with the rows that
   * miss a partner; complete rows stay as they are.
   */
  function addFiles(paths: readonly string[], slot: Slot | null) {
    if (paths.length === 0) return;
    pairing.current = pairing.current.then(async () => {
      const base = pairsNow.current;
      const input = pairingInput(base, slot ?? dropGroup(base), paths);
      try {
        const answer = await unwrap(
          () => commands.pairAudioFiles(input.references, input.others),
          "The files could not be paired",
        );
        // Ids for each new row and an empty one, taken here rather than while React renders.
        const ids = Array.from({ length: answer.length + 1 }, () => nextId.current++);
        setPairs((before) => {
          let at = 0;
          return withPairing(before, input, answer, () => ids[at++] ?? -1);
        });
        setPickError(null);
      } catch (e: unknown) {
        setPickError(messageOf(e));
      }
    });
  }

  /** The single view's "Choose…": the file of `slot` in the open row. */
  async function pick(id: number, slot: Slot) {
    setPickError(null);
    let selected: string | string[] | null;
    try {
      selected = await open({
        multiple: false,
        directory: false,
        title: slot === "reference" ? "Choose the reference" : "Choose the other release",
        filters: pickFilters(slot),
      });
    } catch (e: unknown) {
      setPickError(`The dialog could not be opened: ${messageOf(e)}`);
      return;
    }
    if (typeof selected !== "string") return;
    const path = selected;
    setPairs((before) => withFile(before, id, slot, path));
    patch(id, () => ({ alignError: null }));
  }

  /** The list's "Add references…" and "Add other releases…". */
  async function pickMany(slot: Slot) {
    setPickError(null);
    let selected: string | string[] | null;
    try {
      selected = await open({
        multiple: true,
        directory: false,
        title: slot === "reference" ? "Add references" : "Add other releases",
        filters: pickFilters(slot),
      });
    } catch (e: unknown) {
      setPickError(`The dialog could not be opened: ${messageOf(e)}`);
      return;
    }
    if (selected === null) return;
    addFiles(typeof selected === "string" ? [selected] : selected, slot);
  }

  /** Takes the files of `slot` out of the list; their measurements waiting or running are cancelled. */
  function clearGroup(slot: Slot) {
    for (const { pair: p, facts: f } of rows) {
      const job = p.state.align;
      if (p[slot] !== null && job !== null && measuringNow(f)) cancel(job.id, setPickError);
    }
    const id = nextId.current++;
    setPairs((before) => withoutGroup(before, slot, () => id));
  }

  /**
   * Cancels the measurements waiting or running for tracks a row no longer uses once `change` and
   * `nextShared` apply (D152); a later "Measure all" measures the new ones.
   */
  function cancelStale(nextShared: Shared, change: (p: Pair) => Pair) {
    for (const { pair: p, facts: f } of rows) {
      const job = p.state.align;
      if (job === null || !measuringNow(f)) continue;
      if (factsOf(change(p), tracksOf, jobOf, names, nextShared).alignKey !== f.alignKey) cancel(job.id, setPickError);
    }
  }

  /** The kind of track every row measures with on one side; `null`: each file's default track (D152). */
  function setKind(slot: Slot, kind: string | null) {
    const next: Shared = slot === "reference" ? { ...shared, referenceKind: kind } : { ...shared, otherKind: kind };
    cancelStale(next, (p) => p);
    setShared(next);
  }

  /** A track chosen for one episode, or `null` to follow the choice for all episodes again (D152). */
  function setRowTrack(id: number, slot: Slot, track: number | null) {
    const row = rows.find((r) => r.pair.id === id);
    const path = row?.pair[slot] ?? null;
    if (path === null) return;
    const field = slot === "reference" ? "referenceChoice" : "otherChoice";
    const choice = track === null ? null : { path, id: track };
    cancelStale(shared, (p) => (p.id === id ? { ...p, state: { ...p.state, [field]: choice } } : p));
    patch(id, () => ({ [field]: choice }));
  }

  /** The audio tracks of one file of a row and the one it uses, for the list (D152). */
  function trackPickOf(row: BatchRow, slot: Slot): TrackPick {
    const load = row.facts[slot];
    const options = load.tracks === null ? [] : trackOptions(load.tracks, names);
    const { otherTrack: measuredTrack, addTrack: added, addUse: adding } = row.facts;
    const isOther = slot === "other";
    return {
      options,
      use: isOther ? row.facts.otherUse : row.facts.referenceUse,
      loading: load.loading,
      error: load.error,
      adds: isOther && added !== measuredTrack ? (options.find((o) => o.id === added)?.label ?? null) : null,
      addMissing: isOther && adding.kindMissing && !adding.own,
    };
  }

  function cancel(id: number, show: (message: string) => void) {
    unwrap(() => commands.cancelJob(id), "Cancelling was not sent").catch((e: unknown) => show(messageOf(e)));
  }

  /** Measures the row `p` (with what follows from it, `f`); one started before for it is no longer wanted. */
  async function measurePair(p: Pair, f: PairFacts) {
    const key = f.alignKey;
    if (key === null || p.reference === null || f.referenceTrack === null || p.other === null || f.otherTrack === null)
      return;
    const id = p.id;
    const showError = (message: string) => patch(id, () => ({ alignError: message }));
    patch(id, () => ({ alignError: null }));
    if (p.state.align !== null && measuringNow(f)) cancel(p.state.align.id, showError);
    const request = {
      reference: p.reference,
      referenceTrack: f.referenceTrack,
      other: p.other,
      otherTrack: f.otherTrack,
      referenceSpeech: f.sources.reference,
      otherSpeech: f.sources.other,
    };
    try {
      const job = await unwrap(() => commands.startAudioAlign(request), "Measuring could not start");
      patch(id, () => ({ align: { id: job, key } }));
    } catch (e: unknown) {
      showError(messageOf(e));
    }
  }

  /** "Measure all": each row not measured yet, in the order of the list (the jobs run one after the other). */
  async function measureAll() {
    setStartingAll(true);
    try {
      for (const { pair: p, facts: f } of rows) {
        if (wantsMeasuring(f)) await measurePair(p, f);
      }
    } finally {
      setStartingAll(false);
    }
  }

  /** Cancels the measurements and the tracks being added of the list that wait or run (D151). */
  function stopAll() {
    for (const { pair: p, facts: f } of rows) {
      const job = p.state.align;
      if (job !== null && measuringNow(f)) cancel(job.id, (message) => patch(p.id, () => ({ alignError: message })));
      const writeJob = p.state.merge;
      if (writeJob !== null && writingNow(f)) cancel(writeJob.id, (message) => patch(p.id, () => ({ mergeError: message })));
    }
  }

  /** Adds the track of row `p` (with what follows from it, `f`) as `mergeTarget` says. */
  async function startMerge(p: Pair, f: PairFacts, mergeTarget: MergeTarget, folder: NewFileFolder | null) {
    if (p.reference === null || p.other === null || f.addTrack === null || f.offsetMs === null) return;
    patchFiles(p, { mergeError: null });
    const request = {
      reference: p.reference,
      other: p.other,
      // The offset holds for the whole file, so a track other than the measured one may be added (D156).
      otherTrack: f.addTrack,
      offsetMs: f.offsetMs,
      language: keptIfEmpty(f.language),
      name: keptIfEmpty(f.name),
      target: mergeTarget,
      // Unused when the reference is replaced.
      folder: folder ?? { kind: "outputFolder" as const },
      // A track at another speed is stretched with its own measured factor (D174).
      speed: f.speed,
    };
    try {
      const job = await unwrap(() => commands.startAudioMerge(request), "Adding the track could not start");
      patchFiles(p, { merge: { id: job, target: request.target } });
    } catch (e: unknown) {
      patchFiles(p, { mergeError: messageOf(e) });
    }
  }

  /** Adds the tracks of `ready`, one job each, in list order (D151). */
  async function mergeAll(ready: readonly BatchRow[], mergeTarget: MergeTarget, folder: NewFileFolder | null) {
    setStartingWrite(true);
    try {
      for (const { pair: p, facts: f } of ready) await startMerge(p, f, mergeTarget, folder);
    } finally {
      setStartingWrite(false);
    }
  }

  /** Ticks or unticks every row (D151). */
  const tickAll = (on: boolean) =>
    setPairs((before) => before.map((p) => (hasFiles(p) ? { ...p, state: { ...p.state, checked: on } } : p)));

  return {
    names,
    pairs,
    rows,
    factsFor,
    shared,
    setShared,
    pickError,
    setPickError,
    startingAll,
    startingWrite,
    patch,
    addFiles,
    pick,
    pickMany,
    clearGroup,
    setKind,
    setRowTrack,
    trackPickOf,
    cancel,
    measurePair,
    measureAll,
    stopAll,
    startMerge,
    mergeAll,
    tickAll,
  };
}
