import { useEffect, useRef, useState } from "react";
import { type Job_Serialize } from "@/bindings";
import { type BackTarget } from "@/components/back-button";
import { emptyPair, neighbour, type PairState } from "@/lib/audio-batch";
import { useAudioSyncLook } from "./use-audio-sync-look";
import { BatchView } from "./batch-view";
import { PairView } from "./pair-view";
import { useAudioPairs } from "./use-audio-pairs";
import { useAudioPlayer } from "./use-audio-player";
import { useSaveTarget } from "./use-save-target";
import { useSpeechPicks } from "./use-speech-picks";

/** The single view's row while the list shows and none is open: never changed (D150). */
const PLACEHOLDER = emptyPair(-1);

/**
 * The "Audio sync" tab (D141, D142): a reference file and its audio track, a second track from
 * another video or a bare audio file, the measured offset, and adding the track moved by it, as a
 * new file or in place of the reference. Measuring and writing run as jobs in the backend; their
 * progress stands beside the buttons, since the bottom bar shows only on Main.
 *
 * `dropped`: files dropped on the window while the tab is shown, counted so a repeat counts too.
 * Hidden, not unmounted, outside its tab: files, measurement and fields stay.
 */
export function AudioSyncTab({
  active,
  jobs,
  outputDir,
  onChooseOutputDir,
  dropped,
  back,
}: {
  active: boolean;
  jobs: readonly Job_Serialize[];
  /** The output folder of the settings; `null`: beside the reference. */
  outputDir: string | null;
  /**
   * Asks for the output folder (the one Remux uses, chosen in Main's bottom bar), starting near
   * `nearFile`; the folder saved, or `null` when cancelled or failed (the error shows as a banner).
   */
  onChooseOutputDir: (nearFile: string | null) => Promise<string | null>;
  dropped: { paths: string[]; seq: number } | null;
  back: BackTarget | null;
}) {
  const model = useAudioPairs(jobs);
  const { rows, pairs, addFiles } = model;
  const save = useSaveTarget(outputDir, onChooseOutputDir);
  /** The look of the dock, what is heard and on which ear, whether a mark loops, and the zoom (D148). */
  const { look, keepLook, error: lookError } = useAudioSyncLook();
  /** The row open in the single view while the list shows (two rows or more). */
  const [openId, setOpenId] = useState<number | null>(null);

  const listing = rows.length >= 2;
  const openRow = listing ? (rows.find((r) => r.pair.id === openId) ?? null) : null;
  // The single view: the open row, or the one pair there is; the list shows when neither.
  const pair = listing ? (openRow?.pair ?? PLACEHOLDER) : pairs[0];
  const showList = listing && openRow === null;
  const facts = model.factsFor(pair);
  const patchOpen = (change: Partial<PairState>) => model.patch(pair.id, () => change);
  const speechPick = useSpeechPicks(pair.id, facts, model);
  const player = useAudioPlayer({ active, jobs, pair, facts, look, lookError, keepLook, patchOpen });

  // Files dropped while the tab is shown (D142, D150).
  const handledDrop = useRef<number | null>(null);
  const latestAdd = useRef(addFiles);
  useEffect(() => {
    latestAdd.current = addFiles;
  });
  useEffect(() => {
    if (dropped === null || dropped.seq === handledDrop.current) return;
    handledDrop.current = dropped.seq;
    latestAdd.current(dropped.paths, null);
  }, [dropped]);

  if (showList) return <BatchView active={active} back={back} model={model} save={save} onOpen={setOpenId} />;

  const index = openRow === null ? -1 : rows.indexOf(openRow);
  const ordered = rows.map((r) => r.pair);
  const episode =
    openRow === null
      ? null
      : { index, count: rows.length, previous: neighbour(ordered, pair.id, -1), following: neighbour(ordered, pair.id, 1) };
  return (
    <PairView
      active={active}
      back={back}
      model={model}
      save={save}
      pair={pair}
      facts={facts}
      episode={episode}
      look={look}
      keepLook={keepLook}
      player={player}
      speechPick={speechPick}
      onOpen={setOpenId}
    />
  );
}
