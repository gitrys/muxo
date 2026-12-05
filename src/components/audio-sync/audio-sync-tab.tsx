import { useCallback, useEffect, useRef, useState, type ReactNode } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { AudioWaveform, CircleAlert, CircleCheck, FolderOpen, LoaderCircle, Plus, TriangleAlert, X } from "lucide-react";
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
import { useBackendValue } from "@/hooks/use-backend-value";
import { FIELD, SegmentedControl, SettingRow, SettingsSection } from "@/components/settings/settings-form";
import { MpvEditorArea } from "@/components/subtitles/mpv-editor-area";
import { Button } from "@/components/ui/button";
import {
  alignResultOf,
  chosenTrack,
  defaultsFor,
  dropInto,
  formatOffset,
  jobPhase,
  keptIfEmpty,
  laneLabel,
  measureBlocker,
  newTrackSummary,
  newFileFolder,
  nextDropSlot,
  parseOffset,
  pickFilters,
  playBlocker,
  playFrom,
  replaceBlocker,
  replaceQuestion,
  resultSummary,
  sameSound,
  speechChanged,
  speechFor,
  speechOptions,
  speechSources,
  showKey,
  stretchOf,
  targetText,
  trackOptions,
  wishOf,
  withItem,
  writeBlocker,
  writeWarning,
  type FolderChoice,
  type JobPhase,
  type PlaySound,
  type Slot,
  type Slots,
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
import { messageOf, unwrap } from "@/lib/backend";
import { offsetKeyOf, type AudioSyncAction } from "@/lib/shortcuts";
import { cn } from "@/lib/utils";
import { FileSlot, type SpeechPick } from "./file-slot";
import { OffsetChart } from "./offset-chart";
import { WaveformDock } from "./waveform-dock";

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

/** A wish sent to the two mpv (D146), with the files it is for. */
type Sent = { key: string; wish: AudioWish_Deserialize };

type Loaded = { path: string; seq: number; tracks: Track_Serialize[] | null; error: string | null };

/**
 * The tracks of `path`, read by the backend; again when `seq` changes (after the file was
 * replaced). Only the answer for the current path and `seq` counts.
 */
function useAudioTracks(path: string | null, seq: number) {
  const [loaded, setLoaded] = useState<Loaded | null>(null);
  useEffect(() => {
    if (path === null) return;
    let current = true;
    unwrap(() => commands.audioTracks(path), "The tracks could not be read")
      .then((tracks) => current && setLoaded({ path, seq, tracks, error: null }))
      .catch((e: unknown) => current && setLoaded({ path, seq, tracks: null, error: messageOf(e) }));
    return () => {
      current = false;
    };
  }, [path, seq]);
  const fresh = loaded !== null && loaded.path === path && loaded.seq === seq ? loaded : null;
  return { loading: path !== null && fresh === null, tracks: fresh?.tracks ?? null, error: fresh?.error ?? null };
}

/**
 * The tab's job `id` from the backend's list. An ended one stays known here, since the backend
 * keeps only the newest jobs and may drop it from the list later.
 */
function useOwnJob(jobs: readonly Job_Serialize[], id: number | null): Job_Serialize | undefined {
  const [ended, setEnded] = useState<Job_Serialize | null>(null);
  const listed = id === null ? undefined : jobs.find((j) => j.id === id);
  const over = listed !== undefined && listed.state !== "queued" && listed.state !== "running";
  if (over && (ended?.id !== listed.id || ended.state !== listed.state)) setEnded(listed);
  return listed ?? (ended !== null && ended.id === id ? ended : undefined);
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
  dropped,
  back,
}: {
  active: boolean;
  jobs: readonly Job_Serialize[];
  /** The output folder of the settings; `null`: beside the reference. */
  outputDir: string | null;
  dropped: { paths: string[]; seq: number } | null;
  back: BackTarget | null;
}) {
  const { names } = useLanguageNames();
  const [slots, setSlots] = useState<Slots>({ reference: null, other: null });
  const [referenceChoice, setReferenceChoice] = useState<{ path: string; id: number } | null>(null);
  const [otherChoice, setOtherChoice] = useState<{ path: string; id: number } | null>(null);
  const [pickError, setPickError] = useState<string | null>(null);
  /** The measurement started, and the files and tracks it is for. */
  const [align, setAlign] = useState<{ id: number; key: string } | null>(null);
  const [alignError, setAlignError] = useState<string | null>(null);
  const [merge, setMerge] = useState<{ id: number; target: MergeTarget } | null>(null);
  const [mergeError, setMergeError] = useState<string | null>(null);
  /** As typed; `edited` once changed by hand, so a measurement no longer fills it. */
  const [offset, setOffset] = useState({ text: "0", edited: false });
  /** Language and name as typed, for the track they were typed for. */
  const [fields, setFields] = useState<{ key: string; language: string; name: string } | null>(null);
  const [target, setTarget] = useState<MergeTarget>("newFile");
  /** The folder of a new file (D142 addendum); the one chosen stays while Muxo runs. */
  const [folderChoice, setFolderChoice] = useState<FolderChoice>("outputFolder");
  const [chosenFolder, setChosenFolder] = useState<string | null>(null);
  const [asking, setAsking] = useState(false);
  /** Where the waveforms look, for the measurement it was set for (D143). */
  const [viewState, setViewState] = useState<{ id: number; view: View } | null>(null);
  const [handledDrop, setHandledDrop] = useState<number | null>(null);
  /** The subtitles that tell where someone speaks, per file (D144). */
  const [speechChoice, setSpeechChoice] = useState<Record<Slot, SpeechChoice | null>>({ reference: null, other: null });
  /** Which "Speech from" is unfolded, kept for the next start (D145); folded in until read. */
  const speechOpen = useBackendValue(commands.speechFromOpen, "Whether “Speech from” is open");
  /** What the mouse set in the waves, for the measurement it was set in (D145); played from (D146). */
  const [markingState, setMarkingState] = useState<(Marking & { seq: number }) | null>(null);
  /** The look of the dock, what is heard and whether a mark loops (D146), and the zoom: kept for the
   * next measurement and start (D148). */
  const storedLook = useBackendValue(commands.audioSyncLook, "The look of the waveforms");
  const [changedLook, setChangedLook] = useState<AudioSyncLook_Serialize | null>(null);
  const [lookError, setLookError] = useState<string | null>(null);
  const lookSave = useRef<number | undefined>(undefined);
  const look = changedLook ?? storedLook.value ?? DEFAULT_LOOK;
  const { hear, looped: loop } = look;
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
  /** The two mpv as last answered or heard of: for which files, and whether they play. */
  const [player, setPlayer] = useState<{ key: string; playing: boolean } | null>(null);
  const [starting, setStarting] = useState(false);
  const [playError, setPlayError] = useState<string | null>(null);
  /** The last wish sent: what the two mpv should do now, as far as the tab knows. */
  const asked = useRef<Sent | null>(null);
  /** One wish travels at a time; of those made meanwhile only the newest follows (with a jump kept). */
  const queue = useRef<{ busy: boolean; next: Sent | null }>({ busy: false, next: null });
  /** Whether the place of the picture stands (mpv inside Muxo), and the reference last shown there. */
  const [placeShown, setPlaceShown] = useState(false);
  const shownFor = useRef<string | null>(null);

  const mergeJob = useOwnJob(jobs, merge?.id ?? null);
  const mergePhase = merge === null ? null : jobPhase(mergeJob, "Adding the track");
  // After "Replace source" the reference has one track more: read it anew.
  const referenceSeq = merge?.target === "replaceSource" && mergeJob?.state === "succeeded" ? merge.id : 0;
  const reference = useAudioTracks(slots.reference, referenceSeq);
  const other = useAudioTracks(slots.other, 0);
  const referenceTrack = chosenTrack(reference.tracks, referenceChoice, slots.reference);
  const otherTrack = chosenTrack(other.tracks, otherChoice, slots.other);
  const speechTracks = {
    reference: reference.tracks === null ? [] : speechOptions(reference.tracks, names),
    other: other.tracks === null ? [] : speechOptions(other.tracks, names),
  };
  const speechNow = {
    reference: speechFor(speechChoice.reference, slots.reference),
    other: speechFor(speechChoice.other, slots.other),
  };
  const sources = {
    reference: speechSources(speechNow.reference, speechTracks.reference),
    other: speechSources(speechNow.other, speechTracks.other),
  };

  // The measurement counts only for the files and tracks it was made for.
  const alignKey =
    slots.reference !== null && referenceTrack !== null && slots.other !== null && otherTrack !== null
      ? JSON.stringify([slots.reference, referenceTrack, slots.other, otherTrack])
      : null;
  const anyAlignJob = useOwnJob(jobs, align?.id ?? null);
  const alignJob = align !== null && align.key === alignKey ? anyAlignJob : undefined;
  const alignPhase = align !== null && align.key === alignKey ? jobPhase(alignJob, "Measuring") : null;
  const result = alignResultOf(alignJob);
  const summary = result === null ? null : resultSummary(result);
  const measured = result !== null && summary?.adopt ? result.offsetMs : null;

  const offsetShown = !offset.edited && measured !== null ? String(measured) : offset.text;
  const offsetMs = parseOffset(offsetShown);
  const typeOffset = (text: string) => setOffset({ text, edited: true });
  const nudge = (step: number) => typeOffset(String((offsetMs ?? 0) + step));
  // A new measurement starts with the whole reference in view.
  const view =
    result === null || align === null
      ? null
      : viewState !== null && viewState.id === align.id
        ? viewState.view
        : startView(result.referenceMs, look.zoomMs);
  const showView = (next: View) => {
    if (align === null || result === null) return;
    setViewState({ id: align.id, view: next });
    // Zoomed (slider, Ctrl+wheel, a point of the chart): the width stays for the next measurement.
    const zoomMs = keptZoom(next, result.referenceMs);
    if (view !== null && next.spanMs !== view.spanMs && zoomMs !== look.zoomMs) keepLook({ zoomMs });
  };

  const otherKey = slots.other !== null && otherTrack !== null ? JSON.stringify([slots.other, otherTrack]) : "";
  const defaults = defaultsFor(other.tracks?.find((t) => t.id === otherTrack));
  const language = fields?.key === otherKey ? fields.language : defaults.language;
  const name = fields?.key === otherKey ? fields.name : defaults.name;
  const typeField = (change: { language?: string; name?: string }) =>
    setFields({ key: otherKey, language, name, ...change });

  const notReplaceable = replaceBlocker(slots.reference);
  const shownTarget: MergeTarget = notReplaceable === null ? target : "newFile";
  const measuring = alignPhase?.phase === "running";
  const writing = mergePhase?.phase === "running";
  // A drop while the tab is shown fills the next slot (D142); while a track is added the files
  // stay, as "Choose…" is off then.
  if (dropped !== null && dropped.seq !== handledDrop) {
    setHandledDrop(dropped.seq);
    if (!writing) {
      setSlots(dropInto(slots, dropped.paths));
      setAlignError(null);
    }
  }
  const measureOff = measureBlocker({
    reference: slots.reference,
    referenceTrack,
    other: slots.other,
    otherTrack,
    measuring,
  });
  const folder = newFileFolder(folderChoice, outputDir, chosenFolder);
  const writeOff = writeBlocker({
    reference: slots.reference,
    other: slots.other,
    otherTrack,
    offset: offsetMs,
    target: shownTarget,
    folder,
    writing,
  });

  async function pick(slot: Slot) {
    setPickError(null);
    let selected: string | string[] | null;
    try {
      selected = await open({
        multiple: false,
        directory: false,
        title: slot === "reference" ? "Choose the reference" : "Choose the track to add",
        filters: pickFilters(slot),
      });
    } catch (e: unknown) {
      setPickError(`The dialog could not be opened: ${messageOf(e)}`);
      return;
    }
    if (typeof selected !== "string") return;
    setSlots((before) => ({ ...before, [slot]: selected }));
    setAlignError(null);
  }

  /** Changes the subtitles chosen for the file in `slot`. */
  function changeSpeech(slot: Slot, change: (choice: SpeechChoice) => SpeechChoice) {
    const now = speechNow[slot];
    if (now !== null) setSpeechChoice((before) => ({ ...before, [slot]: change(now) }));
  }

  /** Adds SRT files timed to the file in `slot` to where someone speaks in it. */
  async function addSpeechFiles(slot: Slot) {
    setPickError(null);
    let selected: string | string[] | null;
    try {
      selected = await open({
        multiple: true,
        directory: false,
        title: slot === "reference" ? "Subtitles of the reference" : "Subtitles of the track to add",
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
    setMergeError(null);
    let selected: string | string[] | null;
    try {
      selected = await open({
        directory: true,
        multiple: false,
        title: "Choose the folder for the new file",
        defaultPath: chosenFolder ?? undefined,
      });
    } catch (e: unknown) {
      setMergeError(`The dialog could not be opened: ${messageOf(e)}`);
      return;
    }
    if (typeof selected !== "string") return;
    setChosenFolder(selected);
    setFolderChoice("chosen");
  }

  function reveal(id: number) {
    unwrap(() => commands.revealAudioMerged(id), "The folder could not be opened").catch((e: unknown) =>
      setMergeError(messageOf(e)),
    );
  }

  function cancel(id: number, show: (message: string) => void) {
    unwrap(() => commands.cancelJob(id), "Cancelling was not sent").catch((e: unknown) => show(messageOf(e)));
  }

  async function measure() {
    if (alignKey === null || slots.reference === null || referenceTrack === null || slots.other === null || otherTrack === null)
      return;
    setAlignError(null);
    // A measurement still running for files chosen before is no longer wanted.
    if (align !== null && (anyAlignJob?.state === "queued" || anyAlignJob?.state === "running")) cancel(align.id, setAlignError);
    const request = {
      reference: slots.reference,
      referenceTrack,
      other: slots.other,
      otherTrack,
      referenceSpeech: sources.reference,
      otherSpeech: sources.other,
    };
    try {
      const id = await unwrap(() => commands.startAudioAlign(request), "Measuring could not start");
      setAlign({ id, key: alignKey });
    } catch (e: unknown) {
      setAlignError(messageOf(e));
    }
  }

  async function add() {
    if (writeOff !== null || slots.reference === null || slots.other === null || otherTrack === null || offsetMs === null)
      return;
    setMergeError(null);
    const request = {
      reference: slots.reference,
      other: slots.other,
      otherTrack,
      offsetMs,
      language: keptIfEmpty(language),
      name: keptIfEmpty(name),
      target: shownTarget,
      // Unused when the reference is replaced.
      folder: folder ?? { kind: "outputFolder" as const },
    };
    try {
      const id = await unwrap(() => commands.startAudioMerge(request), "Adding the track could not start");
      setMerge({ id, target: request.target });
    } catch (e: unknown) {
      setMergeError(messageOf(e));
    }
  }

  // The question stands only while the reference can still be replaced.
  const askingNow = asking && shownTarget === "replaceSource";
  const next = nextDropSlot(slots);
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

  // Playing both tracks together (D146): the backend runs two mpv in step; the tab sends what it
  // wants and hears back where they stand.
  const marking = lanes !== null && markingState?.seq === lanes.seq ? markingState : NOTHING_MARKED;
  const playKey = lanes === null ? null : alignKey;
  const playerOpen = player !== null && playKey !== null && player.key === playKey;
  const playing = playerOpen && player.playing;
  const sound: PlaySound | null =
    offsetMs === null ? null : { offsetMs, hear, stretch: stretchOf(marking.mark, loop) };
  const playOff = playBlocker({ measured: lanes !== null, offset: offsetMs });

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
          // Nothing is asked of them any more, so leaving the tab does not start them to pause.
          if (waiting.next === null) asked.current = null;
        }
        next = waiting.next;
        waiting.next = null;
      }
      waiting.busy = false;
      setStarting(false);
    })();
  }, []);

  /** Whether the two mpv should play, as last asked or heard of. */
  const askedPlaying = () =>
    asked.current !== null && asked.current.key === playKey ? asked.current.wish.playing : playing;

  // A change of the offset, of what is heard or of the stretch counts at once while they are open.
  useEffect(() => {
    const last = asked.current;
    if (!playerOpen || lanes === null || sound === null || last === null || last.key !== playKey) return;
    if (sameSound(last.wish, sound)) return;
    send({ key: playKey, wish: wishOf(lanes, sound, last.wish.playing, null) });
  });

  // Where they stand: the line follows them, and the view follows the line out of sight.
  const heard = useRef<(state: AudioPlayChanged_Deserialize) => void>(() => {});
  useEffect(() => {
    heard.current = (state) => {
      if (state.closed) {
        // mpv's window was closed (or the editor took it over): Play starts them anew.
        asked.current = null;
        setPlayer(null);
        return;
      }
      // While a wish travels, what they say may be from before it.
      const last = asked.current;
      if (queue.current.busy || last === null) return;
      if (last.wish.playing !== state.playing) {
        // Paused or played in mpv's own window, or stopped at the end of the stretch.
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

  // The reference shows at the top right as soon as it is chosen, paused at its start (D146
  // addendum 2); once per file and track, so a closed mpv stays closed until other files or Play.
  const toShow = showKey({ active, placeShown, reference: slots.reference, track: referenceTrack });
  useEffect(() => {
    if (toShow === null || toShow === shownFor.current || slots.reference === null || referenceTrack === null) return;
    shownFor.current = toShow;
    const path = slots.reference;
    const track = referenceTrack;
    unwrap(() => commands.audioSyncShow(path, track), "The reference could not be shown").catch((e: unknown) =>
      setPlayError(messageOf(e)),
    );
  }, [toShow, slots.reference, referenceTrack]);

  // Left for another tab, or other files chosen: they pause (an mpv inside Muxo pauses by itself).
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
      send({ key: playKey, wish: wishOf(lanes, sound, false, null) });
      return;
    }
    const at = playFrom(marking.cursorMs, marking.mark);
    setMarkingState({ mark: marking.mark, cursorMs: at, seq: lanes.seq });
    const turned = view === null ? null : followCursor(view, null, at, lanes.reference.durationMs);
    if (turned !== null) showView(turned);
    if (playerOpen) setPlayer({ key: playKey, playing: true });
    else setStarting(true);
    send({ key: playKey, wish: wishOf(lanes, sound, true, at) });
  }

  /** A click or a new mark; while they are open, they jump there, playing on if they played. */
  function changeMarking(next: Marking) {
    if (lanes === null) return;
    setMarkingState({ ...next, seq: lanes.seq });
    // A mark drawn further only changes where it ends: the sound follows by itself.
    if (!playerOpen || playKey === null || sound === null || next.cursorMs === marking.cursorMs) return;
    const nextSound = { ...sound, stretch: stretchOf(next.mark, loop) };
    send({ key: playKey, wish: wishOf(lanes, nextSound, askedPlaying(), playFrom(next.cursorMs, next.mark)) });
  }

  // The keys of the user's test script (D147), doing what the buttons, boxes and a click do.
  useAudioSyncKeys(active, (action) => {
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

  return (
    // The settings and the offset chart scroll above; the waveform dock stays at the bottom (D143).
    <div className={cn("relative flex min-h-0 min-w-0 flex-1 flex-col", !active && "hidden")}>
      <div className="@container min-h-0 flex-1 overflow-y-auto px-6 py-4 [scrollbar-gutter:stable]">
        <div className="grid grid-cols-1 items-start gap-x-8 gap-y-5 @min-[70rem]:grid-cols-[36rem_minmax(0,1fr)]">
          <div className="flex min-w-0 max-w-[52rem] flex-col gap-5">
            <header className="flex flex-col gap-1">
              <div className="flex items-start gap-3">
                <h2 className="min-w-0 flex-1 truncate text-xl font-bold">Audio sync</h2>
                {back !== null && <BackButton back={back} />}
              </div>
              <p className="text-sm text-muted-foreground">
                Line up an audio track from another release with a video, then add it moved by the offset. Drop files on
                the window or choose them.
              </p>
              {pickError !== null && <Note text={pickError} tone="error" />}
            </header>

            <FileSlot
              title="Reference"
              empty="Drop a video here, or choose one. Its audio track is the one to line up with."
              path={slots.reference}
              loading={reference.loading}
              error={reference.error}
              options={reference.tracks === null ? [] : trackOptions(reference.tracks, names)}
              track={referenceTrack}
              next={next === "reference"}
              disabled={writing}
              speech={speechPick("reference")}
              onPick={() => void pick("reference")}
              onTrack={(id) => slots.reference !== null && setReferenceChoice({ path: slots.reference, id })}
            />
            <FileSlot
              title="Track to add"
              empty="A video with the track, or a bare audio file (AC-3, DTS, FLAC, …)."
              path={slots.other}
              loading={other.loading}
              error={other.error}
              options={other.tracks === null ? [] : trackOptions(other.tracks, names)}
              track={otherTrack}
              next={next === "other"}
              disabled={writing}
              speech={speechPick("other")}
              onPick={() => void pick("other")}
              onTrack={(id) => slots.other !== null && setOtherChoice({ path: slots.other, id })}
            />

            <div className="flex flex-col gap-1.5">
              <div className="flex min-h-8 flex-wrap items-center gap-3">
                <Button size="sm" disabled={measureOff !== null} onClick={() => void measure()}>
                  <AudioWaveform aria-hidden />
                  {alignPhase !== null && alignPhase.phase !== "running" ? "Measure again" : "Measure offset"}
                </Button>
                {alignPhase !== null && alignPhase.phase !== "succeeded" && (
                  <JobLine phase={alignPhase} onCancel={() => align !== null && cancel(align.id, setAlignError)} />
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
                      onClick={() => setOffset({ text: String(measured), edited: false })}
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
                <SegmentedControl
                  label="Save as"
                  value={shownTarget}
                  disabled={writing}
                  options={[
                    { value: "newFile", label: "New file" },
                    {
                      value: "replaceSource",
                      label: "Replace source",
                      disabled: notReplaceable !== null,
                      title: notReplaceable ?? undefined,
                    },
                  ]}
                  onChange={(value) => {
                    setTarget(value);
                    setAsking(false);
                  }}
                />
                {shownTarget === "newFile" && (
                  <div className="flex flex-wrap items-center gap-2">
                    <SegmentedControl<FolderChoice>
                      label="Folder of the new file"
                      // A chosen folder shows as chosen only once there is one.
                      value={folder?.kind ?? "chosen"}
                      disabled={writing}
                      options={[
                        {
                          value: "outputFolder",
                          label: "Output folder",
                          disabled: outputDir === null,
                          title: outputDir === null ? "No output folder is set in Settings" : outputDir,
                        },
                        { value: "besideReference", label: "Beside the reference" },
                        { value: "chosen", label: "Other folder…" },
                      ]}
                      onChange={(value) => {
                        if (value === "chosen" && chosenFolder === null) void pickFolder();
                        else setFolderChoice(value);
                      }}
                    />
                    {folderChoice === "chosen" && (
                      <Button size="sm" variant="outline" className="h-7 px-2 text-xs" disabled={writing} onClick={() => void pickFolder()}>
                        <FolderOpen aria-hidden />
                        Choose…
                      </Button>
                    )}
                  </div>
                )}
              </SettingRow>
            </SettingsSection>

          </div>

          {/* mpv inside Muxo above (D146), the offset over time below; it stays in sight while the
              settings scroll, and stands above them in one column (D146 addendum 2). */}
          <div className="order-first flex min-w-0 flex-col @min-[70rem]:sticky @min-[70rem]:top-0 @min-[70rem]:order-none">
            <MpvEditorArea
              active={active}
              placeholder="The reference shows here once it is chosen."
              onPlace={setPlaceShown}
            />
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
            {summary !== null && (
              <span
                className={cn("flex shrink-0 items-center gap-1 font-medium", summary.tone === "success" ? "text-success" : "text-warning")}
                title={summary.title}
              >
                {summary.tone === "success" ? (
                  <CircleCheck className="h-3.5 w-3.5" aria-hidden />
                ) : (
                  <TriangleAlert className="h-3.5 w-3.5" aria-hidden />
                )}
                {summary.tone === "success" ? "Fits" : "Check"}
              </span>
            )}
            <span className="min-w-0 truncate" title={trackSummary}>
              {trackSummary}
            </span>
          </span>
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
              onCancel={() => merge !== null && cancel(merge.id, setMergeError)}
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
          loop,
          playing,
          starting,
          off: playOff,
          error: playError ?? lookError ?? storedLook.error,
          onHear: setHear,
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
