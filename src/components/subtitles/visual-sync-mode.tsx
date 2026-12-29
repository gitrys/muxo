import { useCallback, useEffect, useRef, useState } from "react";
import { ChevronDown, CircleAlert, Crosshair, Pause, Play, Tv } from "lucide-react";
import {
  commands,
  type CueRow,
  type MpvStep,
  type Retime,
  type RetimeCheck_Serialize,
  type VisualLines_Serialize,
} from "@/bindings";
import { Button } from "@/components/ui/button";
import { blockedProps } from "@/lib/blocked";
import { Popover, PopoverContent, PopoverTrigger } from "@/components/ui/popover";
import { messageOf, unwrap } from "@/lib/backend";
import { playLabel, shiftText, srtTime } from "@/lib/manual-sync";
import type { BatchRow } from "@/lib/subtitle-batch";
import { showToast } from "@/lib/toasts";
import { cn } from "@/lib/utils";
import {
  findCues,
  keepLines,
  lineOf,
  moveTo,
  onCues,
  pickLine,
  pointsOf,
  positionOf,
  setHere,
  setPos,
  steppedPos,
  FRAME_SLACK_MS,
  startVisual,
  type SceneKey,
  type VisualSync,
} from "@/lib/visual-sync";

const HEADING = "text-2xs font-semibold tracking-wider text-muted-foreground uppercase";
/** How long mpv's preview waits for the scenes to stay still. */
const PREVIEW_DELAY_MS = 300;
/** The range of "Play … and back" (backend: `VISUAL_PLAY_MIN_MS` … `VISUAL_PLAY_MAX_MS`, steps of `VISUAL_PLAY_STEP_MS`). */
const PLAY_MIN_MS = 500;
const PLAY_MAX_MS = 10_000;
const PLAY_STEP_MS = 500;
/** Lines the line picker lists at once; a search narrows them. */
const PICK_LIMIT = 200;
const NUDGES: { label: string; title: string; step: MpvStep }[] = [
  { label: "−1 s", title: "One second earlier", step: { kind: "by", ms: -1000 } },
  { label: "−0.1 s", title: "A tenth of a second earlier", step: { kind: "by", ms: -100 } },
  { label: "−1 frame", title: "One frame back", step: { kind: "frameBack" } },
  { label: "+1 frame", title: "One frame on", step: { kind: "frameForward" } },
  { label: "+0.1 s", title: "A tenth of a second later", step: { kind: "by", ms: 100 } },
  { label: "+1 s", title: "One second later", step: { kind: "by", ms: 1000 } },
];
const SCENES: { key: SceneKey; title: string; letter: string }[] = [
  { key: "a", title: "Scene A · start", letter: "A" },
  { key: "b", title: "Scene B · end", letter: "B" },
];

/**
 * "Visual sync" (D105): two lines put where they are spoken, the rest follows the line through
 * them (a shift and, for another frame rate, a stretch). mpv shows the video, standing still on
 * the scene; "Set A here" takes where mpv stands (the scene's own time when mpv only shows its
 * frame, D186). The scenes live in the tab (`visual`), so the cue
 * list can pick their lines too.
 */
export function VisualSyncMode({
  row,
  audio,
  blocked,
  playBlocked,
  onShowMpvTools,
  cues,
  visual: given,
  onVisual: change,
  onApplied,
  lines,
  playMs,
  onPlayMs,
}: {
  row: BatchRow;
  audio: number | null;
  blocked: string | null;
  playBlocked: string | null;
  onShowMpvTools: () => void;
  cues: CueRow[] | null;
  visual: VisualSync;
  onVisual: (update: (visual: VisualSync) => VisualSync) => void;
  onApplied: () => void;
  /** The lines the scenes start on (setting, D105 addendum). */
  lines: VisualLines_Serialize;
  /** How long "Play … and back" plays per scene (setting, D106 addendum), and saving another. */
  playMs: Record<SceneKey, number>;
  onPlayMs: (which: SceneKey, ms: number) => Promise<void>;
}) {
  const [busy, setBusy] = useState(false);
  // A slider's value while it is dragged; saved when let go. It stays shown until the save is
  // done: dropped at once, the slider showed the old value until the backend answered.
  const [playDraft, setPlayDraft] = useState<{ which: SceneKey; ms: number; saving?: true } | null>(null);
  const playing = (which: SceneKey) => (playDraft?.which === which ? playDraft.ms : playMs[which]);
  const commitPlay = () => {
    if (playDraft === null || playDraft.saving) return;
    if (playDraft.ms === playMs[playDraft.which]) {
      setPlayDraft(null);
      return;
    }
    const saving = { ...playDraft, saving: true as const };
    setPlayDraft(saving);
    // A slider moved again meanwhile keeps its new value.
    void onPlayMs(saving.which, saving.ms).finally(() => setPlayDraft((d) => (d === saving ? null : d)));
  };
  // The scene "Play … and back" is playing, and how to stop it where it stands (Pause).
  const [playingScene, setPlayingScene] = useState<SceneKey | null>(null);
  const stopPlay = useRef<(() => void) | null>(null);
  const [note, setNote] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [checked, setChecked] = useState<{ key: string; result: RetimeCheck_Serialize | null; error: string | null } | null>(
    null,
  );
  const list = cues ?? [];
  // The lines may have changed since ("Remove HI"): scenes keep their line, not its number (D239).
  const visual = onCues(given, list);
  const onVisual = (update: (visual: VisualSync) => VisualSync) =>
    change((v) => keepLines(update(onCues(v, list)), list, lines));
  const points = pointsOf(visual, list, lines);
  const pointsKey = points === null ? "" : JSON.stringify(points);
  const check = checked !== null && checked.key === pointsKey ? checked : null;
  const valid = points !== null && check?.result != null;
  // What mpv shows the subtitle as: moved, while the preview is on and the scenes make a line.
  const shownRetime: Retime | null = visual.preview && valid ? points : null;
  const { path, trackId } = row;

  useEffect(() => {
    if (pointsKey === "") return;
    let active = true;
    const asked = JSON.parse(pointsKey) as Retime;
    void unwrap(() => commands.retimeCheck(asked), "The scenes could not be checked")
      .then((result) => active && setChecked({ key: pointsKey, result, error: null }))
      .catch((e: unknown) => active && setChecked({ key: pointsKey, result: null, error: messageOf(e) }));
    return () => {
      active = false;
    };
  }, [pointsKey]);

  // The preview follows the scenes. An mpv that shows the subtitle as it is gets the moved one,
  // where it stands; a closed one stays closed ("Go to line" opens it).
  const previewKey = visual.preview && valid ? pointsKey : "";
  const activePos = positionOf(visual, visual.active, list, lines);
  useEffect(() => {
    if (previewKey === "") return;
    const retime = JSON.parse(previewKey) as Retime;
    const timer = window.setTimeout(() => {
      void unwrap(() => commands.mpvPreview(path, trackId, retime), "The preview failed")
        .then(async (shown) => {
          if (shown) return;
          const now = await unwrap(() => commands.mpvPosition(), "mpv could not be asked");
          if (now === null) {
            setNote("mpv is not open; “Go to line” opens it with the preview.");
            return;
          }
          await unwrap(
            () => commands.mpvShowAt({ path, trackId, audioTrackId: audio, atMs: now, paused: true, retime }),
            "mpv could not be started",
          );
        })
        .catch((e: unknown) => setError(messageOf(e)));
    }, PREVIEW_DELAY_MS);
    return () => window.clearTimeout(timer);
  }, [previewKey, path, trackId, audio]);

  const show = (pos: number, paused: boolean) =>
    unwrap(
      () =>
        commands.mpvShowAt({
          path,
          trackId,
          audioTrackId: audio,
          atMs: Math.max(0, Math.round(pos)),
          paused,
          retime: shownRetime,
        }),
      "mpv could not be started",
    );

  /** One thing at a time with mpv: the buttons wait until it is done. */
  function run(task: () => Promise<void>) {
    setBusy(true);
    setError(null);
    setNote(null);
    task()
      .catch((e: unknown) => setError(messageOf(e)))
      .finally(() => setBusy(false));
  }

  const showScene = (which: SceneKey) =>
    run(async () => {
      const pos = positionOf(visual, which, list, lines);
      if (pos === null) return;
      onVisual((v) => ({ ...v, active: which }));
      await show(pos, true);
    });

  const goToLine = (which: SceneKey) =>
    run(async () => {
      const line = lineOf(visual, which, list, lines);
      if (line === null) return;
      onVisual((v) => moveTo(v, which, line.startMs));
      await show(line.startMs, true);
    });

  const pick = (which: SceneKey, cue: CueRow) =>
    run(async () => {
      onVisual((v) => pickLine(v, which, cue));
      await show(cue.startMs, true);
    });

  const nudge = (which: SceneKey, step: MpvStep) =>
    run(async () => {
      const pos = positionOf(visual, which, list, lines);
      if (pos === null) return;
      // ±1 s and ±0.1 s are counted from the scene's time, not from mpv's frame, so they add up
      // exactly (D186); mpv shows the frame there.
      if (step.kind === "by") {
        const next = steppedPos(pos, step.ms);
        onVisual((v) => moveTo(v, which, next));
        await show(next, true);
        return;
      }
      // A frame step works on what mpv shows: the scene is shown first unless mpv stands on it
      // (it may stand elsewhere after a Pause, D186).
      const at = visual.active === which ? await unwrap(() => commands.mpvPosition(), "mpv could not be asked") : null;
      if (at === null || Math.abs(at - pos) > FRAME_SLACK_MS) await show(pos, true);
      const now = await unwrap(() => commands.mpvStep(step), "mpv could not step");
      if (now === null) setNote("mpv is not open; “Go to line” opens it.");
      else onVisual((v) => moveTo(v, which, now));
    });

  const playAndBack = (which: SceneKey) =>
    run(async () => {
      const pos = positionOf(visual, which, list, lines);
      if (pos === null) return;
      onVisual((v) => ({ ...v, active: which }));
      await show(pos, false);
      // Only the Pause button stays open while it plays: it stops the wait.
      setPlayingScene(which);
      const paused = await new Promise<boolean>((done) => {
        const timer = window.setTimeout(() => done(false), playing(which));
        stopPlay.current = () => {
          window.clearTimeout(timer);
          done(true);
        };
      });
      stopPlay.current = null;
      setPlayingScene(null);
      if (!paused) {
        await show(pos, true);
        return;
      }
      // Paused: mpv stops where it stands, but the scene keeps its time, so the next Play starts
      // there again (D186). "Set A here" can still take mpv's place.
      const now = await unwrap(() => commands.mpvPosition(), "mpv could not be asked");
      if (now === null) {
        setNote("mpv is not open; “Go to line” opens it.");
        return;
      }
      await show(now, true);
    });

  const set = (which: SceneKey) =>
    run(async () => {
      const now = await unwrap(() => commands.mpvPosition(), "mpv could not be asked");
      if (now === null) setNote("mpv is not open; “Go to line” opens it.");
      // mpv shows the frame at the scene's time: the scene's time counts, not the frame's (D186).
      else onVisual((v) => setHere(v, which, setPos(positionOf(v, which, list, lines), now)));
    });

  const togglePreview = (on: boolean) => {
    if (on) {
      onVisual((v) => ({ ...v, preview: true }));
      return;
    }
    run(async () => {
      const now = (await unwrap(() => commands.mpvPosition(), "mpv could not be asked")) ?? activePos;
      onVisual((v) => ({ ...v, preview: false }));
      if (now !== null)
        await unwrap(
          () => commands.mpvShowAt({ path, trackId, audioTrackId: audio, atMs: now, paused: true, retime: null }),
          "mpv could not be started",
        );
    });
  };

  const apply = () => {
    if (points === null || !valid) return;
    const name = row.fileName;
    const start = points.kind === "points" ? points.a.to - points.a.from : 0;
    const end = points.kind === "points" ? points.b.to - points.b.from : 0;
    run(async () => {
      await unwrap(() => commands.retimeSubtitle(path, trackId, points), "Moving the lines failed");
      onVisual(() => startVisual(row.key));
      onApplied();
      showToast(`Moved the lines of ${name}: start ${shiftText(start)}, end ${shiftText(end)}. “Restore original” undoes it.`, "info");
    });
  };

  const disabled = blocked !== null || busy || cues === null || cues.length === 0;
  // Without mpv the buttons stay reachable and say why (style guide §7, G5); while busy they are
  // simply off.
  const mpvOff = (label: string, idle: string | undefined, variant: "outline" | "ghost" = "outline") => {
    const off = blockedProps(playBlocked, label, idle, variant);
    return { ...off, disabled: playBlocked === null && disabled };
  };
  const mpvReady = !disabled && playBlocked === null;

  let resultMain = "Set scene A and scene B to see the result";
  let resultSub = "Put each line where it is spoken in mpv, then “Set A here” and “Set B here”.";
  let resultTone = "text-muted-foreground";
  if (points !== null && points.kind === "points") {
    if (check?.error != null) {
      resultMain = check.error;
      resultSub = "Check both scenes.";
      resultTone = "text-warning";
    } else if (check?.result != null) {
      // A stretch the backend could not write as a number comes as null: an even shift then.
      const factor = check.result.factor ?? 1;
      const { frameRates } = check.result;
      resultMain = `Start ${shiftText(points.a.to - points.a.from)} · end ${shiftText(points.b.to - points.b.from)} · speed ×${factor.toFixed(5)}`;
      resultSub =
        frameRates !== null
          ? `Looks like a frame rate change: ${frameRates[0]} → ${frameRates[1]} fps`
          : Math.abs(factor - 1) < 0.0002
            ? "One even shift"
            : "No common frame rate: check both scenes.";
    } else {
      resultMain = "Checking…";
      resultSub = "";
    }
  }

  return (
    <>
      {playBlocked !== null && (
        <p className="flex flex-wrap items-center gap-2 text-xs text-warning">
          <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
          {playBlocked}
          <Button variant="outline" size="sm" onClick={onShowMpvTools}>
            <Tv aria-hidden />
            Show mpv in Tools
          </Button>
        </p>
      )}
      <div className="grid items-start gap-3 [grid-template-columns:repeat(auto-fill,minmax(26rem,1fr))]">
        {SCENES.map((scene) => {
          const line = lineOf(visual, scene.key, list, lines);
          const pos = positionOf(visual, scene.key, list, lines);
          const state = visual[scene.key];
          const active = visual.active === scene.key;
          const isPlaying = playingScene === scene.key;
          const playOff = isPlaying
            ? { title: "Stops here; the scene keeps its time, and Play starts there again" }
            : mpvOff(playLabel(playing(scene.key)), undefined);
          // "Set" needs mpv on this scene; it says so instead of only looking off (G5).
          const setOff = blockedProps(
            active ? playBlocked : "mpv shows the other scene: “Show in mpv” first",
            `Set ${scene.letter} here`,
            "Takes where mpv stands now",
            "outline",
          );
          const nudgeOff = (n: { label: string; title: string }) => mpvOff(n.label, n.title);
          return (
            <section
              key={scene.key}
              aria-label={scene.title}
              className={cn("flex flex-col gap-2.5 rounded-md border bg-card p-3", active && "border-primary/60")}
            >
              <div className="flex items-center gap-2">
                <h3 className={cn(HEADING, "flex-1")}>{scene.title}</h3>
                <span
                  className={cn(
                    "rounded-pill border px-2 py-0.5 text-2xs",
                    state.set === null ? "text-muted-foreground" : "border-success/40 bg-success/15 text-success",
                  )}
                >
                  {state.set === null ? "Not set" : `Set ${srtTime(state.set)}`}
                </span>
                <Button
                  variant="ghost"
                  size="sm"
                  {...mpvOff(active ? "Shown in mpv" : "Show in mpv", undefined, "ghost")}
                  onClick={() => {
                    if (mpvReady) showScene(scene.key);
                  }}
                >
                  <Tv aria-hidden />
                  {active ? "Shown in mpv" : "Show in mpv"}
                </Button>
              </div>
              <LinePicker
                label={`Line of scene ${scene.letter}`}
                cues={list}
                line={line}
                disabled={disabled}
                onPick={(cue) => pick(scene.key, cue)}
              />
              <p className="flex flex-wrap items-baseline gap-x-3">
                <span className="font-mono text-base font-semibold tabular-nums">{pos === null ? "–" : srtTime(pos)}</span>
                {line !== null && pos !== null && (
                  <span className="text-xs text-muted-foreground">
                    line at {line.start} · {shiftText(pos - line.startMs)}
                  </span>
                )}
              </p>
              <div className="flex flex-wrap gap-1">
                {NUDGES.map((n) => (
                  <Button
                    key={n.label}
                    variant="outline"
                    size="sm"
                    {...nudgeOff(n)}
                    className={cn("h-7 px-2 text-xs", nudgeOff(n).className)}
                    onClick={() => {
                      if (mpvReady) nudge(scene.key, n.step);
                    }}
                  >
                    {n.label}
                  </Button>
                ))}
              </div>
              <div className="flex flex-wrap items-center gap-1.5">
                <Button
                  variant="outline"
                  size="sm"
                  {...mpvOff("Go to line", undefined)}
                  onClick={() => {
                    if (mpvReady) goToLine(scene.key);
                  }}
                >
                  <Crosshair aria-hidden />
                  Go to line
                </Button>
                {/* The slider right under the button sets how long it plays, per scene (D106). */}
                <span className="flex w-44 flex-col">
                  <Button
                    variant="outline"
                    size="sm"
                    {...playOff}
                    className={cn("w-full", "className" in playOff && playOff.className)}
                    onClick={() => {
                      if (isPlaying) stopPlay.current?.();
                      else if (mpvReady) playAndBack(scene.key);
                    }}
                  >
                    {isPlaying ? <Pause aria-hidden /> : <Play aria-hidden />}
                    {isPlaying ? "Pause" : playLabel(playing(scene.key))}
                  </Button>
                  <input
                    type="range"
                    min={PLAY_MIN_MS}
                    max={PLAY_MAX_MS}
                    step={PLAY_STEP_MS}
                    value={playing(scene.key)}
                    aria-label={`How long “Play and back” plays for scene ${scene.letter}`}
                    aria-valuetext={playLabel(playing(scene.key))}
                    title="How long it plays before it goes back"
                    disabled={disabled}
                    className="mt-1 h-1.5 w-full cursor-pointer accent-primary disabled:cursor-default disabled:opacity-50"
                    onChange={(e) => setPlayDraft({ which: scene.key, ms: Number(e.target.value) })}
                    onPointerUp={commitPlay}
                    onKeyUp={commitPlay}
                    onBlur={commitPlay}
                  />
                </span>
                <span className="flex-1" />
                <Button
                  variant="outline"
                  size="sm"
                  {...setOff}
                  disabled={setOff["aria-disabled"] === undefined && disabled}
                  className={cn("border-primary/60 text-primary", setOff.className)}
                  onClick={() => {
                    if (setOff["aria-disabled"] === undefined && !disabled) set(scene.key);
                  }}
                >
                  Set {scene.letter} here
                </Button>
              </div>
            </section>
          );
        })}
      </div>

      <div className="flex flex-wrap items-center gap-3 rounded-md border bg-card px-3 py-2">
        <div className="min-w-0 flex-1">
          <p className={cn("text-sm font-medium", resultTone === "text-warning" && "text-warning")}>{resultMain}</p>
          {resultSub !== "" && <p className="text-xs text-muted-foreground">{resultSub}</p>}
        </div>
        <label className="flex items-center gap-1.5 text-xs text-muted-foreground">
          <input
            type="checkbox"
            checked={visual.preview}
            disabled={!mpvReady || !valid}
            onChange={(e) => togglePreview(e.target.checked)}
          />
          Preview in mpv
        </label>
        <Button size="sm" disabled={disabled || !valid} onClick={apply}>
          Apply
        </Button>
      </div>
      {note !== null && <p className="text-xs text-muted-foreground">{note}</p>}
      {error !== null && (
        <p role="alert" className="flex items-center gap-1.5 text-xs text-destructive">
          <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
          {error}
        </p>
      )}
    </>
  );
}

/** The line of a scene: the cue shown, a search (text, number, time) and the cues found. */
function LinePicker({
  label,
  cues,
  line,
  disabled,
  onPick,
}: {
  label: string;
  cues: CueRow[];
  line: CueRow | null;
  disabled: boolean;
  onPick: (cue: CueRow) => void;
}) {
  const [open, setOpen] = useState(false);
  const [search, setSearch] = useState("");
  const found = findCues(cues, search, PICK_LIMIT);
  const searching = search.trim() !== "";
  // When the list appears, the chosen line stands in its middle (plan 17d): only the list scrolls,
  // the focus stays in the search field. A stable ref runs once per list, not on every keystroke.
  const toChosen = useCallback((list: HTMLUListElement | null) => {
    const chosen = list?.querySelector<HTMLElement>('[data-chosen="true"]');
    if (list == null || chosen == null) return;
    list.scrollTop = chosen.offsetTop - (list.clientHeight - chosen.offsetHeight) / 2;
  }, []);
  return (
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverTrigger asChild>
        <button
          type="button"
          aria-label={label}
          disabled={disabled}
          className="flex h-9 w-full min-w-0 items-center gap-2 rounded-md border bg-background px-2 text-left text-sm outline-hidden hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-50"
        >
          <span className="min-w-0 flex-1 truncate">
            {line === null ? (
              "No lines"
            ) : (
              <>
                <span className="font-mono text-xs text-muted-foreground tabular-nums">
                  #{line.index} {line.start}
                </span>{" "}
                {line.text.replace(/\n/g, " ")}
              </>
            )}
          </span>
          <ChevronDown className="h-3.5 w-3.5 shrink-0 text-muted-foreground" aria-hidden />
        </button>
      </PopoverTrigger>
      <PopoverContent align="start" className="flex w-[28rem] flex-col gap-2 p-2">
        <input
          type="text"
          autoFocus
          aria-label="Find a line by text, number or time"
          placeholder="Find text, #number or 23:29"
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          className="h-8 w-full rounded-md border bg-background px-2 text-sm placeholder:text-muted-foreground focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring"
        />
        {found.length === 0 ? (
          <p className="px-1 text-xs text-muted-foreground">No line matches.</p>
        ) : (
          <ul ref={toChosen} aria-label="Lines" className="relative flex max-h-72 flex-col overflow-y-auto">
            {found.map((cue) => (
              <li key={cue.index}>
                <button
                  type="button"
                  data-chosen={line?.index === cue.index}
                  aria-current={line?.index === cue.index ? "true" : undefined}
                  onClick={() => {
                    setOpen(false);
                    onPick(cue);
                  }}
                  className={cn(
                    "flex w-full items-start gap-2 rounded-sm px-1.5 py-1 text-left text-xs outline-hidden hover:bg-accent focus-visible:bg-accent focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring",
                    line?.index === cue.index && "bg-primary/10",
                  )}
                >
                  <span className="w-10 shrink-0 text-right text-muted-foreground tabular-nums">{cue.index}</span>
                  <span className="w-20 shrink-0 font-mono text-2xs leading-4">{cue.start}</span>
                  <span className="min-w-0 flex-1">{cue.text.replace(/\n/g, " ")}</span>
                </button>
              </li>
            ))}
          </ul>
        )}
        {searching && found.length === PICK_LIMIT && (
          <p className="px-1 text-2xs text-muted-foreground">The first {PICK_LIMIT} matches; a longer search narrows them.</p>
        )}
      </PopoverContent>
    </Popover>
  );
}
