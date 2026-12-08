import { useCallback, useEffect, useState } from "react";
import { commands, type Job_Serialize } from "@/bindings";
import { messageOf, unwrap } from "@/lib/backend";
import { soundStatus, type SoundAnswer, type SoundStatus } from "@/lib/audio-sync";
import { useOwnJobs } from "./use-own-jobs";

/** The tracks to hear together (D155): the reference's and the other's, each with its file. */
export type SoundTracks = { reference: string; referenceTrack: number; other: string; otherTrack: number };

/**
 * Whether the sound of the pair shown can be heard (D155): asked of the backend for `playKey`; a
 * measurement keeps it, what is missing the backend prepares as a job, and once that succeeded
 * it is asked again. `askSoundAgain` asks anew, e.g. after Play failed (the sound may be gone or
 * the sound card runs at another rate now).
 */
export function useSoundReady(
  jobs: readonly Job_Serialize[],
  playKey: string | null,
  tracks: SoundTracks | null,
): { soundNow: SoundStatus; askSoundAgain: () => void } {
  /** What the backend said of the sound of the pair shown, for which pair and round of asking. */
  const [soundAnswer, setSoundAnswer] = useState<{ key: string; answer: SoundAnswer } | null>(null);
  /** Counts up to ask for the sound again: after its job, or after Play failed. */
  const [soundRound, setSoundRound] = useState(0);
  const askSoundAgain = useCallback(() => setSoundRound((n) => n + 1), []);

  const soundKey = playKey === null ? null : `${playKey}#${soundRound}`;
  const [soundReference, soundReferenceTrack] = tracks === null ? [null, null] : [tracks.reference, tracks.referenceTrack];
  const [soundOther, soundOtherTrack] = tracks === null ? [null, null] : [tracks.other, tracks.otherTrack];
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
  // Prepared: asked again, once per job, so the answer says it is ready (or names what is still
  // missing). Adjusted while rendering, as React advises for state that follows other state.
  const [askedAfter, setAskedAfter] = useState<number | null>(null);
  if (soundJobId !== null && soundJob?.state === "succeeded" && askedAfter !== soundJobId) {
    setAskedAfter(soundJobId);
    askSoundAgain();
  }
  return { soundNow: soundStatus(soundAnswered, soundJob), askSoundAgain };
}
