import { useCallback, useEffect, useRef, useState, type KeyboardEvent, type MouseEvent, type ReactNode } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import {
  AudioWaveform,
  ChevronLeft,
  ChevronRight,
  CircleAlert,
  CircleCheck,
  FolderOpen,
  LoaderCircle,
  Plus,
  TriangleAlert,
  X,
} from "lucide-react";
import {
  commands,
  events,
  type AudioPlayChanged_Deserialize,
  type AudioSyncLook_Serialize,
  type AudioWish_Deserialize,
  type Hear,
  type Job_Serialize,
  type MergeTarget,
  type Track_Serialize,
} from "@/bindings";
import { BackButton, type BackTarget } from "@/components/back-button";
import { useLanguageNames } from "@/components/original-language-picker";
import { useAudioSyncKeys } from "@/hooks/use-audio-sync-keys";
import { OWN_MOUSE_HISTORY, overlayOpen } from "@/hooks/use-mouse-history";
import { useBackendValue } from "@/hooks/use-backend-value";
import { FIELD, SegmentedControl, SettingRow, SettingsSection } from "@/components/settings/settings-form";
import { Button } from "@/components/ui/button";
import {
  formatOffset,
  keptIfEmpty,
  laneLabel,
  measureBlocker,
  newTrackSummary,
  newFileFolder,
  pickFilters,
  playBlocker,
  playFrom,
  replaceBlocker,
  replaceQuestion,
  resultSummary,
  sameSound,
  soundStatus,
  speechChanged,
  stretchOf,
  targetText,
  trackOptions,
  wishOf,
  withItem,
  writeBlocker,
  writeWarning,
  type FolderChoice,
  type JobPhase,
  type PlayLanes,
  type PlaySound,
  type SoundAnswer,
  type Slot,
  type SpeechChoice,
} from "@/lib/audio-sync";
import {
  centerOn,
  DEFAULT_LOOK,
  followCursor,
  keptZoom,
  NOTHING_MARKED,
  startView,
  type Marking,
  type View,
} from "@/lib/audio-view";
import {
  confidenceOf,
  dropGroup,
  emptyPair,
  factsOf,
  fileName,
  hasFiles,
  batchBlocker,
  batchOf,
  isChecked,
  kindsOf,
  measuringNow,
  neighbour,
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
  type TrackLoad,
} from "@/lib/audio-batch";
import { SELECT } from "@/components/sync-dialog";
import { messageOf, unwrap } from "@/lib/backend";
import { MOUSE_BACK, MOUSE_FORWARD } from "@/lib/mouse";
import { offsetKeyOf, type AudioSyncAction } from "@/lib/shortcuts";
import { cn } from "@/lib/utils";
import { CHECKBOX } from "@/components/tri-box";
import { AudioBatchList, type BatchRow, type TrackPick } from "./audio-batch-list";
import { FileSlot, type SpeechPick } from "./file-slot";
import { OffsetChart } from "./offset-chart";
import { WaveformDock } from "./waveform-dock";

/** The single view's row while the list shows and none is open: never changed (D150). */
const PLACEHOLDER = emptyPair(-1);

/** Where Esc belongs to the field, menu or popover it is in, not to the way back (as D108). */
const ESC_TAKEN = "input, textarea, select, [role='menu'], [role='dialog'], [data-radix-popper-content-wrapper]";

/** How long the look of the dock waits after the last change before it is saved (D148). */
const LOOK_SAVE_DELAY_MS = 500;

/** The offset chart under the video, in CSS pixels. */
const CHART_HEIGHT = 160;

/** How far a key moves the offset and the line (D147), as in the user's test script. */
const OFFSET_KEY_STEP: Partial<Record<AudioSyncAction, number>> = {
  minus1: -1,
  plus1: 1,
  minus10: -10,
  plus10: 10,
  minus100: -100,
  plus100: 100,
};
const LINE_KEY_STEP: Partial<Record<AudioSyncAction, number>> = {
  back: -5000,
  ahead: 5000,
  farBack: -30_000,
  farAhead: 30_000,
};

/** A wish sent to the sound engine (D155), with the files it is for. */
type Sent = { key: string; wish: AudioWish_Deserialize };

type Loaded = { seq: number; tracks: Track_Serialize[] | null; error: string | null };

/** How many files have their tracks read at once: a season a few at a time, not all together (D150). */
const TRACK_READS = 3;

/**
 * The tracks of every file in `wanted` (path → seq), read by the backend a few at a time; a file
 * again when its seq changes (after it was replaced). Only the answer for the current seq counts.
 */
function useTrackCache(wanted: ReadonlyMap<string, number>): (path: string | null) => TrackLoad {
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

/**
 * The tab's jobs `ids` from the backend's list. An ended one stays known here, since the backend
 * keeps only the newest jobs and may drop it from the list later.
 */
function useOwnJobs(jobs: readonly Job_Serialize[], ids: readonly number[]): (id: number | null) => Job_Serialize | undefined {
  const [ended, setEnded] = useState<ReadonlyMap<number, Job_Serialize>>(() => new Map());
  const changed = jobs.filter(
    (j) => ids.includes(j.id) && j.state !== "queued" && j.state !== "running" && ended.get(j.id)?.state !== j.state,
  );
  if (changed.length > 0) {
    setEnded((before) => {
      const next = new Map(before);
      for (const job of changed) next.set(job.id, job);
      return next;
    });
  }
  return (id) => (id === null ? undefined : (jobs.find((j) => j.id === id) ?? ended.get(id)));
}

/** The line beside a button while its job runs or once it ended; `done` follows a success. */
function JobLine({ phase, onCancel, done }: { phase: JobPhase; onCancel: () => void; done?: ReactNode }) {
  if (phase.phase === "running") {
    return (
      <span className="flex min-w-0 items-center gap-2">
        <span role="status" className="flex min-w-0 items-center gap-2 text-xs text-muted-foreground">
          <LoaderCircle className="h-3.5 w-3.5 shrink-0 animate-spin text-primary" aria-hidden />
          <span className="truncate">{phase.text}</span>
          {/* The long message is cut short; the percent stays whole beside it. */}
          {phase.percent !== null && (
            <span className="shrink-0 whitespace-nowrap tabular-nums">{phase.percent} %</span>
          )}
        </span>
        <Button size="sm" variant="ghost" className="h-7 px-2 text-xs" onClick={onCancel}>
          <X aria-hidden />
          Cancel
        </Button>
      </span>
    );
  }
  const ok = phase.phase === "succeeded";
  const Icon = ok ? CircleCheck : CircleAlert;
  return (
    <span className="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1">
      <span
        role={ok ? "status" : "alert"}
        className={cn("flex min-w-0 items-start gap-1.5 text-xs", ok ? "text-success" : "text-destructive")}
      >
        <Icon className="mt-px h-3.5 w-3.5 shrink-0" aria-hidden />
        <span className="select-text">{phase.text}</span>
      </span>
      {ok && done}
    </span>
  );
}

/** A message under a row: why a button is off, or what went wrong starting it. */
function Note({ text, tone }: { text: string; tone: "muted" | "warning" | "error" }) {
  const Icon = tone === "error" ? CircleAlert : TriangleAlert;
  return (
    <p
      role={tone === "error" ? "alert" : undefined}
      className={cn(
        "flex items-start gap-1.5 text-xs",
        tone === "muted" && "text-muted-foreground",
        tone === "warning" && "text-warning",
        tone === "error" && "text-destructive",
      )}
    >
      {tone !== "muted" && <Icon className="mt-px h-3.5 w-3.5 shrink-0" aria-hidden />}
      <span className="select-text">{text}</span>
    </p>
  );
}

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
  /** The row open in the single view while the list shows (two rows or more). */
  const [openId, setOpenId] = useState<number | null>(null);
  /** "Measure all" is starting its jobs; a second click would start some twice. */
  const [startingAll, setStartingAll] = useState(false);
  /** "Add tracks to N files" is starting its jobs (D151), or asks before replacing the references. */
  const [startingWrite, setStartingWrite] = useState(false);
  const [askingAll, setAskingAll] = useState(false);
  /**
   * Language and name typed in the list for every row (D151; empty: each track's own) and the kind of
   * track every row measures with (D152; null: each file's default track).
   */
  const [shared, setShared] = useState<Shared>(NOTHING_SHARED);
  const [pickError, setPickError] = useState<string | null>(null);
  const [target, setTarget] = useState<MergeTarget>("newFile");
  /** The folder of a new file (D142 addendum); the one chosen stays while Muxo runs. */
  const [folderChoice, setFolderChoice] = useState<FolderChoice>("outputFolder");
  const [chosenFolder, setChosenFolder] = useState<string | null>(null);
  const [asking, setAsking] = useState(false);
  const handledDrop = useRef<number | null>(null);
  /** Which "Speech from" is unfolded, kept for the next start (D145); folded in until read. */
  const speechOpen = useBackendValue(commands.speechFromOpen, "Whether “Speech from” is open");
  /** The look of the dock, what is heard and on which ear (D155), whether a mark loops (D146), and
   * the zoom: kept for the next measurement and start (D148). */
  const storedLook = useBackendValue(commands.audioSyncLook, "The look of the waveforms");
  const [changedLook, setChangedLook] = useState<AudioSyncLook_Serialize | null>(null);
  const [lookError, setLookError] = useState<string | null>(null);
  const lookSave = useRef<number | undefined>(undefined);
  const look = changedLook ?? storedLook.value ?? DEFAULT_LOOK;
  const { hear, ears, looped: loop } = look;
  /** A change counts at once; it is saved half a second after the last one, not at each step of a slider. */
  const keepLook = (change: Partial<AudioSyncLook_Serialize>) => {
    const next = { ...look, ...change };
    setChangedLook(next);
    window.clearTimeout(lookSave.current);
    lookSave.current = window.setTimeout(() => {
      unwrap(() => commands.setAudioSyncLook(next), "The look of the waveforms could not be saved")
        .then(() => setLookError(null))
        .catch((e: unknown) => setLookError(messageOf(e)));
    }, LOOK_SAVE_DELAY_MS);
  };
  const setHear = (next: Hear) => keepLook({ hear: next });
  const setLoop = (next: boolean) => keepLook({ looped: next });
  const setEars = (next: number) => keepLook({ ears: next });
  /** Muxo's sound as last answered or heard of (D155): for which files, and whether it plays. */
  const [player, setPlayer] = useState<{ key: string; playing: boolean } | null>(null);
  const [starting, setStarting] = useState(false);
  const [playError, setPlayError] = useState<string | null>(null);
  /** The last wish sent: what the sound should do now, as far as the tab knows. */
  const asked = useRef<Sent | null>(null);
  /** One wish travels at a time; of those made meanwhile only the newest follows (with a jump kept). */
  const queue = useRef<{ busy: boolean; next: Sent | null }>({ busy: false, next: null });
  /** What the backend said of the sound of the pair shown (D155), for which pair and round of asking. */
  const [soundAnswer, setSoundAnswer] = useState<{ key: string; answer: SoundAnswer } | null>(null);
  /** Counts up to ask for the sound again: after its job, or after Play failed. */
  const [soundRound, setSoundRound] = useState(0);
  const askSoundAgain = useCallback(() => setSoundRound((n) => n + 1), []);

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
  const listing = rows.length >= 2;
  const openRow = listing ? (rows.find((r) => r.pair.id === openId) ?? null) : null;
  // The single view: the open row, or the one pair there is; the list shows when neither.
  const pair = listing ? (openRow?.pair ?? PLACEHOLDER) : pairs[0];
  const showList = listing && openRow === null;
  const facts = factsOf(pair, tracksOf, jobOf, names, shared);
  const { referenceTrack, otherTrack, addTrack, speechTracks, speechNow, sources, alignKey, alignPhase, result, measured } =
    facts;
  const { offsetShown, offsetMs, mergePhase, otherKey, language, name } = facts;
  const { reference, other } = facts;
  const slots = { reference: pair.reference, other: pair.other };
  const { align, merge, alignError, mergeError } = pair.state;
  /** Changes the state of row `id`; a row gone meanwhile is left alone. */
  const patch = (id: number, change: (state: PairState) => Partial<PairState>) =>
    setPairs((before) => before.map((p) => (p.id === id ? { ...p, state: { ...p.state, ...change(p.state) } } : p)));
  const patchOpen = (change: Partial<PairState>) => patch(pair.id, () => change);
  const summary = result === null ? null : resultSummary(result);
  const confidence = result === null ? null : confidenceOf(result);

  const typeOffset = (text: string) => patchOpen({ offset: { text, edited: true } });
  const nudge = (step: number) => typeOffset(String((offsetMs ?? 0) + step));
  // A new measurement starts with the kept width from the start (D148).
  const viewState = pair.state.viewState;
  const view =
    result === null || align === null
      ? null
      : viewState !== null && viewState.id === align.id
        ? viewState.view
        : startView(result.referenceMs, look.zoomMs);
  const showView = (next: View) => {
    if (align === null || result === null) return;
    patchOpen({ viewState: { id: align.id, view: next } });
    // Zoomed (slider, Ctrl+wheel, a point of the chart): the width stays for the next measurement.
    const zoomMs = keptZoom(next, result.referenceMs);
    if (view !== null && next.spanMs !== view.spanMs && zoomMs !== look.zoomMs) keepLook({ zoomMs });
  };

  const typeField = (change: { language?: string; name?: string }) =>
    patchOpen({ fields: { key: otherKey, language, name, ...change } });

  const notReplaceable = replaceBlocker(slots.reference);
  const shownTarget: MergeTarget = notReplaceable === null ? target : "newFile";
  const measuring = alignPhase?.phase === "running";
  const writing = mergePhase?.phase === "running";
  const writingAny = rows.some((r) => r.facts.mergePhase?.phase === "running");
  const measureOff = measureBlocker({
    reference: slots.reference,
    referenceTrack,
    other: slots.other,
    otherTrack,
    measuring,
  });
  const folder = newFileFolder(folderChoice, outputDir, chosenFolder);
  // The track added in the open episode (D156): chosen here, as for all, or as measured.
  const addOptions = other.tracks === null ? [] : trackOptions(other.tracks, names);
  const addChosen = pair.state.addChoice;
  const addValue =
    facts.addUse.own && addChosen !== null ? String(addChosen.id) : shared.addKind !== null ? "all" : "measured";
  const writeOff = writeBlocker({
    reference: slots.reference,
    other: slots.other,
    // The track written, which need not be the one measured (D156).
    otherTrack: addTrack,
    offset: offsetMs,
    target: shownTarget,
    folder,
    writing,
  });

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

  // Files dropped while the tab is shown (D142, D150).
  const latestAdd = useRef(addFiles);
  useEffect(() => {
    latestAdd.current = addFiles;
  });
  useEffect(() => {
    if (dropped === null || dropped.seq === handledDrop.current) return;
    handledDrop.current = dropped.seq;
    latestAdd.current(dropped.paths, null);
  }, [dropped]);

  /** The single view's "Choose…": the file of `slot` in the open row. */
  async function pick(slot: Slot) {
    const id = pair.id;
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
    setOpenId(null);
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

  /** The kind of track every row adds; `null`: the measured one (D156). Measurements are not touched. */
  function setAddKind(kind: string | null) {
    setShared({ ...shared, addKind: kind });
  }

  /** The track added in the open episode: a track, the measured one, or `null` to follow the choice for all (D156). */
  function setAddTrack(track: number | "measured" | null) {
    if (slots.other === null) return;
    patchOpen({ addChoice: track === null ? null : { path: slots.other, id: track } });
  }

  /** Changes the subtitles chosen for the file in `slot`. */
  function changeSpeech(slot: Slot, change: (choice: SpeechChoice) => SpeechChoice) {
    const now = speechNow[slot];
    if (now !== null) patch(pair.id, (state) => ({ speechChoice: { ...state.speechChoice, [slot]: change(now) } }));
  }

  /** Adds SRT files timed to the file in `slot` to where someone speaks in it. */
  async function addSpeechFiles(slot: Slot) {
    setPickError(null);
    let selected: string | string[] | null;
    try {
      selected = await open({
        multiple: true,
        directory: false,
        title: slot === "reference" ? "Subtitles of the reference" : "Subtitles of the other release",
        filters: [{ name: "SRT subtitles", extensions: ["srt"] }],
      });
    } catch (e: unknown) {
      setPickError(`The dialog could not be opened: ${messageOf(e)}`);
      return;
    }
    if (selected === null) return;
    const paths = typeof selected === "string" ? [selected] : selected;
    changeSpeech(slot, (choice) => ({ ...choice, files: paths.reduce((files, path) => withItem(files, path, true), choice.files) }));
  }

  /** What "Speech from" of `slot` shows and changes. */
  function speechPick(slot: Slot): SpeechPick {
    return {
      options: speechTracks[slot],
      tracks: speechNow[slot]?.tracks ?? [],
      files: speechNow[slot]?.files ?? [],
      onTrack: (id, on) => changeSpeech(slot, (choice) => ({ ...choice, tracks: withItem(choice.tracks, id, on) })),
      onAddFile: () => void addSpeechFiles(slot),
      onRemoveFile: (path) => changeSpeech(slot, (choice) => ({ ...choice, files: withItem(choice.files, path, false) })),
      open: speechOpen.value?.[slot] ?? false,
      openError: speechOpen.error,
      onOpen: (open) => {
        const now = speechOpen.value ?? { reference: false, other: false };
        void speechOpen.save(() => commands.setSpeechFromOpen({ ...now, [slot]: open }));
      },
    };
  }

  /** Asks for the folder of a new file; it is used once one was chosen. */
  async function pickFolder() {
    // In the list no episode is open: the message shows under its buttons.
    const showError = (message: string) => (showList ? setPickError(message) : patchOpen({ mergeError: message }));
    if (!showList) patchOpen({ mergeError: null });
    let selected: string | string[] | null;
    try {
      selected = await open({
        directory: true,
        multiple: false,
        title: "Choose the folder for the new file",
        defaultPath: chosenFolder ?? undefined,
      });
    } catch (e: unknown) {
      showError(`The dialog could not be opened: ${messageOf(e)}`);
      return;
    }
    if (typeof selected !== "string") return;
    setChosenFolder(selected);
    setFolderChoice("chosen");
  }

  /**
   * "Output folder" while none is set: asks for it here instead of pointing elsewhere (it is chosen
   * in Main's bottom bar otherwise); it then counts for Remux too. Cancelled, the choice stays.
   */
  async function pickOutputFolder() {
    if ((await onChooseOutputDir(slots.reference)) !== null) setFolderChoice("outputFolder");
  }

  function reveal(job: number) {
    const id = pair.id;
    unwrap(() => commands.revealAudioMerged(job), "The folder could not be opened").catch((e: unknown) =>
      patch(id, () => ({ mergeError: messageOf(e) })),
    );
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

  const measure = () => void measurePair(pair, facts);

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
  async function startMerge(p: Pair, f: PairFacts, mergeTarget: MergeTarget) {
    if (p.reference === null || p.other === null || f.addTrack === null || f.offsetMs === null) return;
    const id = p.id;
    patch(id, () => ({ mergeError: null }));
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
    };
    try {
      const job = await unwrap(() => commands.startAudioMerge(request), "Adding the track could not start");
      patch(id, () => ({ merge: { id: job, target: request.target } }));
    } catch (e: unknown) {
      patch(id, () => ({ mergeError: messageOf(e) }));
    }
  }

  async function add() {
    if (writeOff === null) await startMerge(pair, facts, shownTarget);
  }

  // "Add tracks to N files" (D151): the ticked rows ready to write, one job each, in list order.
  const batch = batchOf(rows, target, folder);
  async function addAll() {
    setAskingAll(false);
    setStartingWrite(true);
    try {
      for (const { pair: p, facts: f } of batch.ready) await startMerge(p, f, target);
    } finally {
      setStartingWrite(false);
    }
  }

  // The question stands only while the reference can still be replaced.
  const askingNow = asking && shownTarget === "replaceSource";
  const next = dropGroup(pairs);
  const question = slots.reference === null ? "" : replaceQuestion(slots.reference);
  const warning = writeWarning(result);

  const lanes =
    result !== null && align !== null && slots.reference !== null && referenceTrack !== null && slots.other !== null && otherTrack !== null
      ? {
          reference: { path: slots.reference, track: referenceTrack, durationMs: result.referenceMs },
          other: { path: slots.other, track: otherTrack, durationMs: result.otherMs },
          seq: align.id,
          speech: result.speech.map((lane) => ({
            side: lane.side,
            label: laneLabel(lane, speechTracks[lane.side]),
            lines: lane.lines,
          })),
        }
      : null;

  // Playing both tracks together (D155): Muxo's own sound plays them in one stream; the tab sends
  // what it wants and hears back where it stands.
  const markingState = pair.state.markingState;
  const marking = lanes !== null && markingState?.seq === lanes.seq ? markingState : NOTHING_MARKED;
  const setMarkingState = (next: Marking & { seq: number }) => patchOpen({ markingState: next });
  // Play hears the measured track, or with "To add" the track added (D156); for this measurement only.
  const [hearAddedFor, setHearAddedFor] = useState<string | null>(null);
  const hearAdded = hearAddedFor !== null && hearAddedFor === alignKey && addTrack !== null && addTrack !== otherTrack;
  const heardOf = (both: PlayLanes): PlayLanes =>
    hearAdded && addTrack !== null ? { ...both, other: { ...both.other, track: addTrack } } : both;
  const playKey = lanes === null ? null : hearAdded ? `${alignKey}+${addTrack}` : alignKey;
  const playerOpen = player !== null && playKey !== null && player.key === playKey;
  const playing = playerOpen && player.playing;
  const sound: PlaySound | null =
    offsetMs === null ? null : { offsetMs, hear, ears, stretch: stretchOf(marking.mark, loop) };

  // The sound to hear (D155): a measurement keeps it; what is missing the backend prepares as a job.
  const soundKey = playKey === null ? null : `${playKey}#${soundRound}`;
  const [soundReference, soundReferenceTrack] = lanes === null ? [null, null] : [lanes.reference.path, lanes.reference.track];
  const [soundOther, soundOtherTrack] = lanes === null ? [null, null] : [lanes.other.path, heardOf(lanes).other.track];
  useEffect(() => {
    if (soundKey === null || soundReference === null || soundReferenceTrack === null) return;
    if (soundOther === null || soundOtherTrack === null) return;
    let gone = false;
    const answered = (answer: SoundAnswer) => {
      if (!gone) setSoundAnswer({ key: soundKey, answer });
    };
    unwrap(
      () => commands.audioSyncSound(soundReference, soundReferenceTrack, soundOther, soundOtherTrack),
      "The sound could not be looked for",
    )
      .then(answered)
      .catch((e: unknown) => answered({ state: "failed", message: messageOf(e) }));
    return () => {
      gone = true;
    };
  }, [soundKey, soundReference, soundReferenceTrack, soundOther, soundOtherTrack]);
  const soundAnswered = soundAnswer !== null && soundAnswer.key === soundKey ? soundAnswer.answer : null;
  const soundJobId = soundAnswered?.state === "preparing" ? soundAnswered.job : null;
  const soundJobOf = useOwnJobs(jobs, soundJobId === null ? [] : [soundJobId]);
  const soundJob = soundJobOf(soundJobId);
  const soundState = soundJob?.state;
  // Prepared: asked again, so the answer says it is ready (or names what is still missing).
  useEffect(() => {
    if (soundState === "succeeded") askSoundAgain();
  }, [soundState, askSoundAgain]);
  const soundNow = soundStatus(soundAnswered, soundJob);
  const playOff = playBlocker({ measured: lanes !== null, offset: offsetMs, sound: soundNow });
  const soundBusy =
    lanes === null || offsetMs === null
      ? null
      : soundNow.state === "asking"
        ? "Play"
        : soundNow.state === "preparing"
          ? soundNow.percent === null
            ? "Preparing…"
            : `Preparing ${soundNow.percent} %`
          : null;
  const soundError = soundNow.state === "noOutput" || soundNow.state === "failed" ? soundNow.message : null;

  const send = useCallback((sent: Sent) => {
    const waiting = queue.current;
    asked.current = sent;
    if (waiting.busy) {
      // A jump asked for meanwhile still counts when a later wish only changes the sound.
      const before = waiting.next;
      const keep = before !== null && before.key === sent.key && sent.wish.atMs == null ? before.wish.atMs : null;
      waiting.next = keep == null ? sent : { ...sent, wish: { ...sent.wish, atMs: keep } };
      return;
    }
    waiting.busy = true;
    void (async () => {
      let next: Sent | null = sent;
      while (next !== null) {
        const now: Sent = next;
        try {
          await unwrap(() => commands.audioSyncPlay(now.wish), "The tracks could not be played");
          setPlayer({ key: now.key, playing: now.wish.playing });
          setPlayError(null);
        } catch (e: unknown) {
          setPlayer(null);
          setPlayError(messageOf(e));
          // Nothing is asked of it any more, so leaving the tab does not open it to pause.
          if (waiting.next === null) asked.current = null;
          // The sound may be gone (over the limit) or the sound card runs at another rate now.
          askSoundAgain();
        }
        next = waiting.next;
        waiting.next = null;
      }
      waiting.busy = false;
      setStarting(false);
    })();
  }, [askSoundAgain]);

  /** Whether the sound should play, as last asked or heard of. */
  const askedPlaying = () =>
    asked.current !== null && asked.current.key === playKey ? asked.current.wish.playing : playing;

  // A change of the offset, of what is heard, of the ears or of the stretch counts at once while it is open.
  useEffect(() => {
    const last = asked.current;
    if (!playerOpen || lanes === null || sound === null || last === null || last.key !== playKey) return;
    if (sameSound(last.wish, sound)) return;
    send({ key: playKey, wish: wishOf(heardOf(lanes), sound, last.wish.playing, null) });
  });

  // Where it is: the line follows it, and the view follows the line out of sight.
  const heard = useRef<(state: AudioPlayChanged_Deserialize) => void>(() => {});
  useEffect(() => {
    heard.current = (state) => {
      if (state.error != null) {
        // The sound card went away or changed its rate: Play opens the sound anew.
        asked.current = null;
        setPlayer(null);
        setPlayError(state.error);
        askSoundAgain();
        return;
      }
      // While a wish travels, what it says may be from before it.
      const last = asked.current;
      if (queue.current.busy || last === null) return;
      if (last.wish.playing !== state.playing) {
        // Stopped at the end of a stretch played once.
        asked.current = { ...last, wish: { ...last.wish, playing: state.playing } };
        setPlayer((before) => (before === null ? before : { ...before, playing: state.playing }));
      }
      const at = state.positionMs;
      if (last.key !== playKey || lanes === null || at == null) return;
      setMarkingState({ mark: marking.mark, cursorMs: at, seq: lanes.seq });
      if (!state.playing || view === null) return;
      const turned = followCursor(view, marking.cursorMs, at, lanes.reference.durationMs);
      if (turned !== null) showView(turned);
    };
  });
  useEffect(() => {
    const stop = events.audioPlayChanged.listen((event) => heard.current(event.payload));
    return () => {
      void stop.then((unlisten) => unlisten());
    };
  }, []);

  // Left for another tab, or other files chosen: the sound pauses.
  useEffect(() => {
    const last = asked.current;
    if (last === null || !last.wish.playing || (active && last.key === playKey)) return;
    send({ key: last.key, wish: { ...last.wish, playing: false, atMs: null } });
  }, [active, playKey, send]);

  /** ▶ Play from the line (with a mark, from its start when the line is outside it), or ❚❚ Pause. */
  function playOrPause() {
    if (lanes === null || playKey === null || sound === null) return;
    if (playing) {
      setPlayer({ key: playKey, playing: false });
      send({ key: playKey, wish: wishOf(heardOf(lanes), sound, false, null) });
      return;
    }
    const at = playFrom(marking.cursorMs, marking.mark);
    setMarkingState({ mark: marking.mark, cursorMs: at, seq: lanes.seq });
    const turned = view === null ? null : followCursor(view, null, at, lanes.reference.durationMs);
    if (turned !== null) showView(turned);
    if (playerOpen) setPlayer({ key: playKey, playing: true });
    else setStarting(true);
    send({ key: playKey, wish: wishOf(heardOf(lanes), sound, true, at) });
  }

  /** A click or a new mark; while they are open, they jump there, playing on if they played. */
  function changeMarking(next: Marking) {
    if (lanes === null) return;
    setMarkingState({ ...next, seq: lanes.seq });
    // A mark drawn further only changes where it ends: the sound follows by itself.
    if (!playerOpen || playKey === null || sound === null || next.cursorMs === marking.cursorMs) return;
    const nextSound = { ...sound, stretch: stretchOf(next.mark, loop) };
    send({ key: playKey, wish: wishOf(heardOf(lanes), nextSound, askedPlaying(), playFrom(next.cursorMs, next.mark)) });
  }

  // The keys of the user's test script (D147), doing what the buttons, boxes and a click do.
  useAudioSyncKeys(active && !showList, (action) => {
    switch (action) {
      case "play":
        if (playOff === null && !starting) playOrPause();
        return;
      case "hearReference":
        return setHear("reference");
      case "hearTrackToAdd":
        return setHear("trackToAdd");
      case "hearBoth":
        return setHear("both");
      case "loop":
        if (lanes !== null && marking.mark !== null) setLoop(!loop);
        return;
    }
    if (lanes === null) return;
    const offsetStep = OFFSET_KEY_STEP[action];
    if (offsetStep !== undefined) {
      if (!writing) nudge(offsetStep);
      return;
    }
    const lineStep = LINE_KEY_STEP[action];
    if (lineStep === undefined) return;
    // Like a click there: the line moves, a mark goes, and playing they jump with it.
    const durationMs = lanes.reference.durationMs;
    const at = Math.min(Math.max((marking.cursorMs ?? 0) + lineStep, 0), durationMs);
    changeMarking({ mark: null, cursorMs: at });
    const turned = view === null ? null : followCursor(view, null, at, durationMs);
    if (turned !== null) showView(turned);
  });

  // What "Add track" writes, in the bar that stays in sight (D149).
  const trackSummary =
    slots.reference === null
      ? "Choose the files and measure; the track is added from here."
      : newTrackSummary({ offsetMs, language, name, target: shownTarget, folder });

  // An episode of the list (D150): its place, the way back and to the next one (as D108).
  const episode = listing && openRow !== null ? rows.findIndex((r) => r.pair.id === openRow.pair.id) : -1;
  const ordered = rows.map((r) => r.pair);
  const previous = episode < 0 ? null : neighbour(ordered, pair.id, -1);
  const following = episode < 0 ? null : neighbour(ordered, pair.id, 1);
  const episodeRef = useRef<HTMLDivElement>(null);
  // Focused on opening and paging, so Esc reaches it; not the back button, as Space plays (D147).
  useEffect(() => {
    if (openId !== null) episodeRef.current?.focus({ preventScroll: true });
  }, [openId]);
  function episodeKey(event: KeyboardEvent<HTMLDivElement>) {
    if (event.key !== "Escape" || event.defaultPrevented) return;
    if (event.target instanceof Element && event.target.closest(ESC_TAKEN) !== null) return;
    event.preventDefault();
    setOpenId(null);
  }
  // The side buttons are the list's here, not the app's links (D80): back leads to the list.
  const side = (event: MouseEvent<HTMLElement>) => event.button === MOUSE_BACK || event.button === MOUSE_FORWARD;
  const episodeMouse = {
    [OWN_MOUSE_HISTORY]: "",
    onMouseDown: (event: MouseEvent<HTMLElement>) => {
      // Without this the webview might take the button as its own back or forward.
      if (side(event)) event.preventDefault();
    },
    onMouseUp: (event: MouseEvent<HTMLElement>) => {
      if (!side(event)) return;
      event.preventDefault();
      if (event.button === MOUSE_BACK && !overlayOpen()) setOpenId(null);
    },
  };

  /** "Save as" and the folder of a new file: the same for every row, in an episode and in the list (D151). */
  const saveAs = (shown: MergeTarget, blocked: string | null, disabled: boolean, onTarget: () => void) => (
    <>
      <SegmentedControl
        label="Save as"
        value={shown}
        disabled={disabled}
        options={[
          { value: "newFile", label: "New file" },
          {
            value: "replaceSource",
            label: "Replace source",
            disabled: blocked !== null,
            title: blocked ?? undefined,
          },
        ]}
        onChange={(value) => {
          setTarget(value);
          onTarget();
        }}
      />
      {shown === "newFile" && (
        <div className="flex flex-wrap items-center gap-2">
          <SegmentedControl<FolderChoice>
            label="Folder of the new file"
            // A chosen folder shows as chosen only once there is one.
            value={folder?.kind ?? "chosen"}
            disabled={disabled}
            options={[
              {
                value: "outputFolder",
                label: "Output folder",
                title: outputDir === null ? "Choose the output folder (also used by Remux)" : outputDir,
              },
              { value: "besideReference", label: "Beside the reference" },
              { value: "chosen", label: "Other folder…" },
            ]}
            onChange={(value) => {
              if (value === "chosen" && chosenFolder === null) void pickFolder();
              else if (value === "outputFolder" && outputDir === null) void pickOutputFolder();
              else setFolderChoice(value);
            }}
          />
          {folderChoice === "chosen" && (
            <Button size="sm" variant="outline" className="h-7 px-2 text-xs" disabled={disabled} onClick={() => void pickFolder()}>
              <FolderOpen aria-hidden />
              Choose…
            </Button>
          )}
        </div>
      )}
    </>
  );

  const title = (
    <header className="flex flex-col gap-1">
      <div className="flex items-start gap-3">
        <h2 className="min-w-0 flex-1 truncate text-xl font-bold">Audio sync</h2>
        {back !== null && <BackButton back={back} />}
      </div>
      <p className="text-sm text-muted-foreground">
        {showList
          ? "The references and the other releases, paired by episode. Measure all, then open each episode to check it and add its track."
          : "Line up an audio track from another release with a video, then add it moved by the offset. Drop files on the window or choose them; several of each make a list of episodes."}
      </p>
      {pickError !== null && !showList && <Note text={pickError} tone="error" />}
    </header>
  );

  if (showList) {
    const measureAllOff = startingAll
      ? "Starting the measurements…"
      : rows.some((r) => wantsMeasuring(r.facts))
        ? null
        : rows.some((r) => r.facts.alignKey !== null)
          ? "Every pair is measured or being measured."
          : "No pair has both files with an audio track yet.";
    const ready = batch.ready.length;
    const addAllOff = startingWrite
      ? "Starting…"
      : ready === 0
        ? "Tick measured episodes; their tracks are added from here"
        : target === "newFile" && folder === null
          ? "Choose the folder for the new files"
          : null;
    const kindSelect = (slot: Slot, label: string, title: string) => {
      const lists = rows.map((r) => r.facts[slot].tracks);
      const kinds = kindsOf(lists, names);
      const files = lists.filter((tracks) => tracks !== null).length;
      const chosen = slot === "reference" ? shared.referenceKind : shared.otherKind;
      return (
        <label className="flex items-center gap-1.5 text-xs text-muted-foreground" title={title}>
          {label}
          <select
            className={cn(SELECT, "h-7 w-auto max-w-[22rem] text-xs")}
            value={chosen ?? ""}
            onChange={(event) => setKind(slot, event.target.value === "" ? null : event.target.value)}
          >
            <option value="">Default track of each file</option>
            {kinds.map((kind) => (
              <option key={kind.key} value={kind.key}>
                {kind.label} — {kind.files} of {files} files
              </option>
            ))}
            {chosen !== null && !kinds.some((kind) => kind.key === chosen) && (
              <option value={chosen}>In none of these files</option>
            )}
          </select>
        </label>
      );
    };
    const addKinds = kindsOf(rows.map((r) => r.facts.other.tracks), names);
    const addFiles = rows.filter((r) => r.facts.other.tracks !== null).length;
    // Which track each row measures with and which it adds, side by side (D152, D156).
    const trackBar = (
      <div className="flex flex-wrap items-center gap-x-3 gap-y-2 border-t pt-3">
        <span className="text-xs font-semibold">Tracks</span>
        {kindSelect("reference", "Reference track", "The track of the reference the other file is lined up with")}
        {kindSelect("other", "Sync against", "The track of the file to add that is measured against the reference track")}
        <label
          className="flex items-center gap-1.5 text-xs text-muted-foreground"
          title="The track added to the reference; the offset measured with “Sync against” holds for the whole file"
        >
          Track to add
          <select
            className={cn(SELECT, "h-7 w-auto max-w-[22rem] text-xs")}
            value={shared.addKind ?? ""}
            onChange={(event) => setAddKind(event.target.value === "" ? null : event.target.value)}
          >
            <option value="">Same as Sync against</option>
            {addKinds.map((kind) => (
              <option key={kind.key} value={kind.key}>
                {kind.label} — {kind.files} of {addFiles} files
              </option>
            ))}
            {shared.addKind !== null && !addKinds.some((kind) => kind.key === shared.addKind) && (
              <option value={shared.addKind}>In none of these files</option>
            )}
          </select>
        </label>
        <span className="text-2xs text-muted-foreground">
          An episode can use other tracks: choose them in its row or in the episode.
        </span>
      </div>
    );
    const writeBar = (
      <div className="flex flex-wrap items-center gap-x-3 gap-y-2 border-t pt-3">
        <span className="text-xs font-semibold">New tracks</span>
        <label className="flex items-center gap-1.5 text-xs text-muted-foreground">
          Language
          <input
            type="text"
            spellCheck={false}
            placeholder="each track's own"
            maxLength={35}
            className={cn(FIELD, "w-36 font-mono")}
            value={shared.language}
            onChange={(event) => setShared({ ...shared, language: event.target.value })}
          />
        </label>
        <label className="flex items-center gap-1.5 text-xs text-muted-foreground">
          Name
          <input
            type="text"
            placeholder="each track's own"
            maxLength={200}
            className={cn(FIELD, "w-48")}
            value={shared.name}
            onChange={(event) => setShared({ ...shared, name: event.target.value })}
          />
        </label>
        {saveAs(target, null, writingAny, () => setAskingAll(false))}
        <span className="flex-1" />
        <span className="text-xs text-muted-foreground tabular-nums">
          {batch.ticked.length} ticked · {ready} ready
        </span>
        {askingAll && target === "replaceSource" ? (
          <span
            role="group"
            aria-label="Replace the references"
            className="flex items-center gap-2"
            onKeyDown={(event) => {
              if (event.key === "Escape") {
                event.stopPropagation();
                setAskingAll(false);
              }
            }}
          >
            <span className="text-xs text-muted-foreground">
              Replace {ready} {ready === 1 ? "reference" : "references"}? The originals go to the Recycle Bin; on a network drive they stay next to the new file.
            </span>
            <Button size="sm" autoFocus onClick={() => void addAll()}>
              Replace
            </Button>
            <Button size="sm" variant="ghost" onClick={() => setAskingAll(false)}>
              Cancel
            </Button>
          </span>
        ) : (
          <Button
            size="sm"
            disabled={addAllOff !== null}
            title={addAllOff ?? "Adds the tracks of the ticked episodes, one after the other"}
            onClick={() => (target === "replaceSource" ? setAskingAll(true) : void addAll())}
          >
            <Plus aria-hidden />
            Add tracks to {ready} {ready === 1 ? "file" : "files"}
          </Button>
        )}
      </div>
    );
    return (
      <div className={cn("relative flex min-h-0 min-w-0 flex-1 flex-col", !active && "hidden")}>
        <AudioBatchList
          header={title}
          rows={rows}
          error={pickError}
          trackBar={trackBar}
          writeBar={writeBar}
          checkedOf={(row) => isChecked(row.pair, row.facts)}
          blockedOf={(row) => batchBlocker(row.pair, row.facts, target, folder)}
          trackPickOf={trackPickOf}
          measureAllOff={measureAllOff}
          busyAny={rows.some((r) => measuringNow(r.facts) || writingNow(r.facts))}
          clearOff={writingAny ? "A track is being added; wait for it to end." : null}
          onAdd={(slot) => void pickMany(slot)}
          onClear={clearGroup}
          onMeasureAll={() => void measureAll()}
          onStop={stopAll}
          onOpen={setOpenId}
          onTick={(id, on) => patch(id, () => ({ checked: on }))}
          onTickAll={(on) =>
            setPairs((before) => before.map((p) => (hasFiles(p) ? { ...p, state: { ...p.state, checked: on } } : p)))
          }
          onTrack={setRowTrack}
        />
      </div>
    );
  }

  return (
    // The settings and the offset chart scroll above; the waveform dock stays at the bottom (D143).
    <div
      ref={episodeRef}
      tabIndex={episode < 0 ? undefined : -1}
      className={cn("relative flex min-h-0 min-w-0 flex-1 flex-col outline-none", !active && "hidden")}
      onKeyDown={episode < 0 ? undefined : episodeKey}
      {...(episode < 0 ? {} : episodeMouse)}
    >
      {episode >= 0 && (
        <div className="flex shrink-0 flex-wrap items-center gap-2 border-b px-4 py-2">
          <Button size="sm" variant="ghost" onClick={() => setOpenId(null)} title="Back to the list of episodes (Esc, mouse back button)">
            <ChevronLeft aria-hidden />
            All episodes
          </Button>
          <div className="mx-1 h-5 w-px bg-border" aria-hidden />
          <span className="shrink-0 font-mono text-xs font-semibold tabular-nums">{pair.code ?? `#${episode + 1}`}</span>
          <span
            className="min-w-0 flex-1 truncate font-mono text-2xs text-muted-foreground"
            title={[pair.reference, pair.other].filter((path) => path !== null).join("\n")}
          >
            {pair.reference === null ? "Missing reference" : fileName(pair.reference)}
            {" · "}
            {pair.other === null ? "missing other release" : fileName(pair.other)}
          </span>
          <Button
            size="icon-sm"
            variant="ghost"
            aria-label="Previous episode"
            title="Previous episode"
            disabled={previous === null}
            onClick={() => previous !== null && setOpenId(previous)}
          >
            <ChevronLeft />
          </Button>
          <span className="text-xs tabular-nums text-muted-foreground">
            {episode + 1} of {rows.length}
          </span>
          <Button
            size="icon-sm"
            variant="ghost"
            aria-label="Next episode"
            title="Next episode"
            disabled={following === null}
            onClick={() => following !== null && setOpenId(following)}
          >
            <ChevronRight />
          </Button>
        </div>
      )}
      <div className="@container min-h-0 flex-1 overflow-y-auto px-6 py-4 [scrollbar-gutter:stable]">
        <div className="grid grid-cols-1 items-start gap-x-8 gap-y-5 @min-[70rem]:grid-cols-[36rem_minmax(0,1fr)]">
          <div className="flex min-w-0 max-w-[52rem] flex-col gap-5">
            {title}

            <FileSlot
              title="Reference"
              empty="Drop a video here, or choose one. Its audio track is the one to line up with."
              path={slots.reference}
              loading={reference.loading}
              error={reference.error}
              options={reference.tracks === null ? [] : trackOptions(reference.tracks, names)}
              track={referenceTrack}
              next={slots.reference === null && next === "reference"}
              disabled={writing}
              speech={speechPick("reference")}
              onPick={() => void pick("reference")}
              onTrack={(id) => setRowTrack(pair.id, "reference", id)}
              followAll={
                listing
                  ? {
                      on: !facts.referenceUse.own,
                      kindMissing: facts.referenceUse.kindMissing,
                      onFollow: () => setRowTrack(pair.id, "reference", null),
                    }
                  : undefined
              }
            />
            <FileSlot
              title="Other release"
              empty="A video with the track, or a bare audio file (AC-3, DTS, FLAC, …)."
              path={slots.other}
              loading={other.loading}
              error={other.error}
              options={other.tracks === null ? [] : trackOptions(other.tracks, names)}
              track={otherTrack}
              next={slots.other === null && next === "other"}
              disabled={writing}
              speech={speechPick("other")}
              onPick={() => void pick("other")}
              onTrack={(id) => setRowTrack(pair.id, "other", id)}
              followAll={
                listing
                  ? {
                      on: !facts.otherUse.own,
                      kindMissing: facts.otherUse.kindMissing,
                      onFollow: () => setRowTrack(pair.id, "other", null),
                    }
                  : undefined
              }
            />

            <div className="flex flex-col gap-1.5">
              <div className="flex min-h-8 flex-wrap items-center gap-3">
                <Button size="sm" disabled={measureOff !== null} onClick={() => void measure()}>
                  <AudioWaveform aria-hidden />
                  {alignPhase !== null && alignPhase.phase !== "running" ? "Measure again" : "Measure offset"}
                </Button>
                {alignPhase !== null && alignPhase.phase !== "succeeded" && (
                  <JobLine phase={alignPhase} onCancel={() => align !== null && cancel(align.id, (message) => patchOpen({ alignError: message }))} />
                )}
              </div>
              {measureOff !== null && !measuring && <Note text={measureOff} tone="muted" />}
              {result !== null && !measuring && speechChanged(result, sources) && (
                <Note text="The subtitles under “Speech from” changed: measure again to see their lines." tone="muted" />
              )}
              {alignError !== null && <Note text={alignError} tone="error" />}
            </div>

            <SettingsSection title="Result">
              {result !== null && summary !== null ? (
                <div className="flex min-h-16 items-start gap-2.5 py-3">
                  {summary.tone === "success" ? (
                    <CircleCheck className="mt-0.5 h-4 w-4 shrink-0 text-success" aria-hidden />
                  ) : (
                    <TriangleAlert className="mt-0.5 h-4 w-4 shrink-0 text-warning" aria-hidden />
                  )}
                  <div className="flex min-w-0 flex-col gap-0.5">
                    <span className={cn("text-sm font-semibold", summary.tone === "success" ? "text-success" : "text-warning")}>
                      {summary.title}
                    </span>
                    <span className="text-xs text-muted-foreground">{summary.detail}</span>
                  </div>
                </div>
              ) : (
                <p className="flex min-h-16 items-center py-3 text-xs text-muted-foreground">
                  No measurement yet. Measure the offset to see how the tracks line up.
                </p>
              )}
            </SettingsSection>

            <SettingsSection title="New track">
              <SettingRow
                name="Track"
                hint="The track written into the reference. The offset was measured with the track chosen above and holds for the whole file, so another track of it can be added (D156)."
              >
                <select
                  aria-label="Audio track to add"
                  className={cn(SELECT, "w-[26rem] max-w-full")}
                  disabled={writing || addOptions.length === 0}
                  value={addValue}
                  onChange={(event) => {
                    const value = event.target.value;
                    setAddTrack(value === "all" ? null : value === "measured" ? "measured" : Number(value));
                  }}
                >
                  {shared.addKind !== null && (
                    <option value="all">
                      As for all episodes ({addOptions.find((option) => option.id === addTrack)?.label ?? "none"})
                    </option>
                  )}
                  <option value="measured">
                    As measured ({addOptions.find((option) => option.id === otherTrack)?.label ?? "none"})
                  </option>
                  {addOptions.map((option) => (
                    <option key={option.id} value={option.id}>
                      {option.label}
                    </option>
                  ))}
                </select>
                {facts.addUse.kindMissing && !facts.addUse.own && (
                  <Note text="No track of the kind chosen to add here; the measured one would be added. Choose one." tone="warning" />
                )}
              </SettingRow>
              <SettingRow
                name="Offset"
                stacked
                hint="In milliseconds. Positive delays the added track; negative starts it earlier and cuts off what would come before the start."
              >
                <div className="flex flex-wrap items-center gap-1.5">
                  <input
                    type="text"
                    inputMode="numeric"
                    aria-label="Offset in milliseconds"
                    aria-invalid={offsetMs === null || undefined}
                    className={cn(FIELD, "w-28 text-right tabular-nums", offsetMs === null && "border-destructive")}
                    disabled={writing}
                    value={offsetShown}
                    onChange={(event) => typeOffset(event.target.value)}
                  />
                  <span className="mr-2 text-xs text-muted-foreground">ms</span>
                  {[-100, -10, -1, 1, 10, 100].map((step) => (
                    <Button
                      key={step}
                      size="sm"
                      variant="outline"
                      className="h-7 px-2 text-xs tabular-nums"
                      disabled={writing}
                      aria-label={`${step > 0 ? "Add" : "Subtract"} ${Math.abs(step)} ms`}
                      title={`${step > 0 ? "Add" : "Subtract"} ${Math.abs(step)} ms (key ${offsetKeyOf(step)})`}
                      aria-keyshortcuts={offsetKeyOf(step) ?? undefined}
                      onClick={() => nudge(step)}
                    >
                      {step > 0 ? `+${step}` : `−${Math.abs(step)}`}
                    </Button>
                  ))}
                  {measured !== null && offsetMs !== measured && (
                    <Button
                      size="sm"
                      variant="ghost"
                      className="h-7 px-2 text-xs"
                      disabled={writing}
                      onClick={() => patchOpen({ offset: { text: String(measured), edited: false } })}
                    >
                      Use measured ({formatOffset(measured)})
                    </Button>
                  )}
                </div>
                {offsetMs === null && <Note text="Enter whole milliseconds, e.g. -1250 or 480." tone="error" />}
              </SettingRow>
              <SettingRow name="Language" hint="Empty keeps the track's own.">
                <input
                  type="text"
                  spellCheck={false}
                  aria-label="Language of the new track"
                  placeholder="de, en, pt-BR"
                  maxLength={35}
                  className={cn(FIELD, "w-32 font-mono")}
                  disabled={writing}
                  value={language}
                  onChange={(event) => typeField({ language: event.target.value })}
                />
              </SettingRow>
              <SettingRow name="Name" hint="Empty keeps the track's own.">
                <input
                  type="text"
                  aria-label="Name of the new track"
                  maxLength={200}
                  className={cn(FIELD, "w-64")}
                  disabled={writing}
                  value={name}
                  onChange={(event) => typeField({ name: event.target.value })}
                />
              </SettingRow>
              <SettingRow
                name="Save as"
                stacked
                hint={
                  slots.reference === null
                    ? "Choose the reference first."
                    : targetText(shownTarget, folder, slots.reference, outputDir)
                }
              >
                {saveAs(shownTarget, notReplaceable, writing, () => setAsking(false))}
              </SettingRow>
            </SettingsSection>

          </div>

          {/* The offset over time; it stays in sight while the settings scroll, and stands above
              them in one column (D146 addendum 2). No picture since Muxo plays the sound itself (D155). */}
          <div className="order-first flex min-w-0 flex-col @min-[70rem]:sticky @min-[70rem]:top-0 @min-[70rem]:order-none">
            <div className="flex min-w-0 flex-col rounded-lg border bg-card px-4 pt-3">
              {result !== null ? (
                <OffsetChart
                  result={result}
                  fieldOffsetMs={offsetMs}
                  height={CHART_HEIGHT}
                  onPick={(atMs) => showView(centerOn(atMs, 10_000, result.referenceMs))}
                />
              ) : (
                <div className="flex flex-col gap-1 pb-3">
                  <span className="text-xs font-medium text-muted-foreground">Offset over time</span>
                  <div
                    className="flex items-center justify-center rounded-sm border border-dashed px-4 text-center text-sm text-muted-foreground"
                    style={{ height: CHART_HEIGHT }}
                  >
                    The offset each measured window finds appears here.
                  </div>
                </div>
              )}
            </div>
          </div>
        </div>
      </div>

      {/* "Add track" stays in sight while the settings scroll (D149). */}
      <div className="flex shrink-0 flex-col gap-1.5 border-t bg-card px-6 py-2">
        <div className="flex min-h-8 flex-wrap items-center gap-x-3 gap-y-1.5">
          <span className="flex min-w-0 flex-1 items-center gap-2 text-xs text-muted-foreground">
            {summary !== null && confidence !== null && (
              <span
                className={cn(
                  "flex shrink-0 items-center gap-1 font-medium",
                  confidence.tone === "success" ? "text-success" : "text-warning",
                )}
                title={`${summary.title}. ${confidence.detail}.`}
              >
                {confidence.tone === "success" ? (
                  <CircleCheck className="h-3.5 w-3.5" aria-hidden />
                ) : (
                  <TriangleAlert className="h-3.5 w-3.5" aria-hidden />
                )}
                {confidence.tone === "success" ? "Fits" : "Check"}
              </span>
            )}
            <span className="min-w-0 truncate" title={trackSummary}>
              {trackSummary}
            </span>
          </span>
          {episode >= 0 && (
            <label
              className="flex shrink-0 items-center gap-1.5 text-xs text-muted-foreground"
              title="Ticked episodes are added with “Add tracks to N files” in the list"
            >
              <input
                type="checkbox"
                className={CHECKBOX}
                checked={isChecked(pair, facts)}
                onChange={(event) => patchOpen({ checked: event.target.checked })}
              />
              Checked
            </label>
          )}
          {askingNow ? (
            <span
              role="group"
              aria-label={question}
              className="flex shrink-0 items-center gap-2"
              onKeyDown={(event) => {
                if (event.key === "Escape") {
                  event.stopPropagation();
                  setAsking(false);
                }
              }}
            >
              <span className="text-xs text-muted-foreground">{question}</span>
              <Button
                size="sm"
                autoFocus
                onClick={() => {
                  setAsking(false);
                  void add();
                }}
              >
                Replace
              </Button>
              <Button size="sm" variant="ghost" onClick={() => setAsking(false)}>
                Cancel
              </Button>
            </span>
          ) : (
            <Button
              size="sm"
              disabled={writeOff !== null}
              onClick={() => (shownTarget === "replaceSource" ? setAsking(true) : void add())}
            >
              <Plus aria-hidden />
              Add track
            </Button>
          )}
          {mergePhase !== null && (
            <JobLine
              phase={mergePhase}
              onCancel={() => merge !== null && cancel(merge.id, (message) => patchOpen({ mergeError: message }))}
              done={
                merge !== null && (
                  <Button size="sm" variant="ghost" className="h-7 px-2 text-xs" onClick={() => reveal(merge.id)}>
                    <FolderOpen aria-hidden />
                    Show in folder
                  </Button>
                )
              }
            />
          )}
        </div>
        {writeOff !== null && !writing && <Note text={writeOff} tone="muted" />}
        {warning !== null && <Note text={warning} tone="warning" />}
        {mergeError !== null && <Note text={mergeError} tone="error" />}
      </div>

      <WaveformDock
        lanes={lanes}
        view={view}
        offsetMs={offsetMs ?? result?.offsetMs ?? 0}
        disabled={writing}
        marking={marking}
        kept={look}
        onKeep={keepLook}
        player={{
          hear,
          ears,
          loop,
          playing,
          starting,
          busy: soundBusy,
          off: playOff,
          error: playError ?? soundError ?? lookError ?? storedLook.error,
          onHear: setHear,
          onEars: setEars,
          second:
            lanes === null || alignKey === null || addTrack === null || addTrack === otherTrack
              ? null
              : {
                  value: hearAdded ? "toAdd" : "measured",
                  onChange: (value) => setHearAddedFor(value === "toAdd" ? alignKey : null),
                },
          onLoop: setLoop,
          onPlay: playOrPause,
        }}
        onView={showView}
        onOffset={(ms) => typeOffset(String(ms))}
        onMarking={changeMarking}
        onRemeasure={measureOff === null ? () => void measure() : null}
      />
    </div>
  );
}
