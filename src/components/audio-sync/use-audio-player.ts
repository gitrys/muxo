import { useCallback, useEffect, useRef, useState } from "react";
import {
  commands,
  events,
  type AudioPlayChanged_Deserialize,
  type AudioSyncLook_Serialize,
  type AudioWish_Deserialize,
  type Job_Serialize,
} from "@/bindings";
import {
  laneLabel,
  playBlocker,
  playFrom,
  sameSound,
  stretchOf,
  wishOf,
  type PlayLanes,
  type PlaySound,
} from "@/lib/audio-sync";
import { followCursor, keptZoom, NOTHING_MARKED, startView, type Marking, type View } from "@/lib/audio-view";
import { type Pair, type PairFacts, type PairState } from "@/lib/audio-batch";
import { messageOf, unwrap } from "@/lib/backend";
import { useSoundReady } from "./use-sound-ready";

/** A wish sent to the sound engine (D155), with the files it is for. */
type Sent = { key: string; wish: AudioWish_Deserialize };

export type AudioPlayer = ReturnType<typeof useAudioPlayer>;

/**
 * What the waves of the open pair show and play (D143, D155): the two lanes, where they look, the
 * line and the mark, and the sound. It stays while the list shows, so the sound pauses there.
 */
export function useAudioPlayer({
  active,
  jobs,
  pair,
  facts,
  look,
  lookError,
  keepLook,
  patchOpen,
}: {
  active: boolean;
  jobs: readonly Job_Serialize[];
  pair: Pair;
  facts: PairFacts;
  look: AudioSyncLook_Serialize;
  lookError: string | null;
  keepLook: (change: Partial<AudioSyncLook_Serialize>) => void;
  /** Changes the state of the open pair. */
  patchOpen: (change: Partial<PairState>) => void;
}) {
  const { referenceTrack, otherTrack, addTrack, speechTracks, alignKey, result, offsetMs } = facts;
  const { align } = pair.state;
  const { hear, ears, looped: loop } = look;
  /** Muxo's sound as last answered or heard of (D155): for which files, and whether it plays. */
  const [player, setPlayer] = useState<{ key: string; playing: boolean } | null>(null);
  const [starting, setStarting] = useState(false);
  const [playError, setPlayError] = useState<string | null>(null);
  /** The last wish sent: what the sound should do now, as far as the tab knows. */
  const asked = useRef<Sent | null>(null);
  /** One wish travels at a time; of those made meanwhile only the newest follows (with a jump kept). */
  const queue = useRef<{ busy: boolean; next: Sent | null }>({ busy: false, next: null });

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

  const lanes =
    result !== null && align !== null && pair.reference !== null && referenceTrack !== null && pair.other !== null && otherTrack !== null
      ? {
          reference: { path: pair.reference, track: referenceTrack, durationMs: result.referenceMs },
          other: { path: pair.other, track: otherTrack, durationMs: result.otherMs },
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
    offsetMs === null
      ? null
      : // Heard stretched while it is written stretched; Keep pitch is heard resampled (D174).
        { offsetMs, hear, ears, stretch: stretchOf(marking.mark, loop), ratio: facts.speed?.ratio ?? null };

  // The sound to hear (D155): a measurement keeps it; what is missing the backend prepares as a job.
  const { soundNow, askSoundAgain } = useSoundReady(
    jobs,
    playKey,
    lanes === null
      ? null
      : {
          reference: lanes.reference.path,
          referenceTrack: lanes.reference.track,
          other: lanes.other.path,
          otherTrack: heardOf(lanes).other.track,
        },
  );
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

  return {
    lanes,
    view,
    showView,
    marking,
    changeMarking,
    playing,
    starting,
    /** Why Play is off, what it is busy with, and what went wrong. */
    playOff,
    soundBusy,
    error: playError ?? soundError ?? lookError,
    playOrPause,
    /** Which track of the other file is heard, when the one added is not the measured one (D156). */
    second:
      lanes === null || alignKey === null || addTrack === null || addTrack === otherTrack
        ? null
        : {
            value: hearAdded ? ("toAdd" as const) : ("measured" as const),
            onChange: (value: "toAdd" | "measured") => setHearAddedFor(value === "toAdd" ? alignKey : null),
          },
  };
}
