import { useEffect, useRef, useState, type KeyboardEvent, type MouseEvent } from "react";
import { AudioWaveform, ChevronDown, ChevronLeft, ChevronRight, CircleCheck, TriangleAlert } from "lucide-react";
import { type AudioSyncLook_Serialize, type Hear } from "@/bindings";
import { BackButton, type BackTarget } from "@/components/back-button";
import { useAudioSyncKeys } from "@/hooks/use-audio-sync-keys";
import { OWN_MOUSE_HISTORY, overlayOpen } from "@/hooks/use-mouse-history";
import { Button } from "@/components/ui/button";
import { measureBlocker, resultSummary, speechChanged, type Slot } from "@/lib/audio-sync";
import { centerOn, DEFAULT_LOOK, followCursor } from "@/lib/audio-view";
import { fileName, type Pair, type PairFacts, type PairState } from "@/lib/audio-batch";
import { MOUSE_BACK, MOUSE_FORWARD } from "@/lib/mouse";
import { type AudioSyncAction } from "@/lib/shortcuts";
import { ResizeHandle } from "@/components/ui/resize-handle";
import { cn } from "@/lib/utils";
import { type SpeechPick } from "./file-slot";
import { OffsetChart } from "./offset-chart";
import { WaveformDock } from "./waveform-dock";
import { type AudioPairs } from "./use-audio-pairs";
import { type AudioPlayer } from "./use-audio-player";
import { type SaveTarget } from "./use-save-target";
import { JobLine, Note } from "./job-line";
import { PairSettings } from "./pair-settings";

/** Where Esc belongs to the field, menu or popover it is in, not to the way back (as D108). */
const ESC_TAKEN = "input, textarea, select, [role='menu'], [role='dialog'], [data-radix-popper-content-wrapper]";

/** The limits of the offset chart's height and of the settings' width, as `checked()` in Rust (D175). */
const CHART_HEIGHT_MIN = 100;
const CHART_HEIGHT_MAX = 600;
const SETTINGS_WIDTH_MIN = 320;
const SETTINGS_WIDTH_MAX = 640;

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

/** Where the open pair is in the list (D150), and the way to the others. */
export type Episode = { index: number; count: number; previous: number | null; following: number | null };

/**
 * One pair of files (D141, D175): the measurement above the waves, the settings beside them. Opened
 * from the list it has a bar with its place, the way back and to the next episode (as D108).
 */
export function PairView({
  active,
  back,
  player,
  speechPick,
  onOpen,
  model,
  save,
  pair,
  facts,
  episode,
  look,
  keepLook,
}: {
  active: boolean;
  back: BackTarget | null;
  player: AudioPlayer;
  speechPick: (slot: Slot) => SpeechPick;
  /** Opens another episode, or the list again. */
  onOpen: (id: number | null) => void;
  model: AudioPairs;
  save: SaveTarget;
  pair: Pair;
  facts: PairFacts;
  /** Its place in the list; `null`: the only pair, without a list. */
  episode: Episode | null;
  look: AudioSyncLook_Serialize;
  keepLook: (change: Partial<AudioSyncLook_Serialize>) => void;
}) {
  const { referenceTrack, otherTrack, sources, alignPhase, mergePhase, result, offsetMs } = facts;
  const { align, alignError } = pair.state;
  const { lanes, view, showView, marking, changeMarking } = player;
  const patchOpen = (change: Partial<PairState>) => model.patch(pair.id, () => change);
  /** The sizes while a line between the areas is dragged; null: the kept ones (D175). */
  const [settingsWidthDragged, setSettingsWidthDragged] = useState<number | null>(null);
  const [chartHeightDragged, setChartHeightDragged] = useState<number | null>(null);
  const chartHeight = chartHeightDragged ?? look.chartHeight;
  const settingsWidth = settingsWidthDragged ?? look.settingsWidth;
  const setHear = (hear: Hear) => keepLook({ hear });
  const setLoop = (looped: boolean) => keepLook({ looped });
  const summary = result === null ? null : resultSummary(result, facts.stretching);
  const typeOffset = (text: string) => patchOpen({ offset: { text, edited: true } });
  const nudge = (step: number) => typeOffset(String((offsetMs ?? 0) + step));
  const measuring = alignPhase?.phase === "running";
  const writing = mergePhase?.phase === "running";
  const measureOff = measureBlocker({
    reference: pair.reference,
    referenceTrack,
    other: pair.other,
    otherTrack,
    measuring,
  });
  const measure = () => void model.measurePair(pair, facts);

  // The keys of the user's test script (D147), doing what the buttons, boxes and a click do.
  useAudioSyncKeys(active, (action) => {
    switch (action) {
      case "play":
        if (player.playOff === null && !player.starting) player.playOrPause();
        return;
      case "hearReference":
        return setHear("reference");
      case "hearTrackToAdd":
        return setHear("trackToAdd");
      case "hearBoth":
        return setHear("both");
      case "loop":
        if (lanes !== null && marking.mark !== null) setLoop(!look.looped);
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

  const episodeRef = useRef<HTMLDivElement>(null);
  // Focused on opening and paging, so Esc reaches it; not the back button, as Space plays (D147).
  const openId = episode === null ? null : pair.id;
  useEffect(() => {
    if (openId !== null) episodeRef.current?.focus({ preventScroll: true });
  }, [openId]);
  function episodeKey(event: KeyboardEvent<HTMLDivElement>) {
    if (event.key !== "Escape" || event.defaultPrevented) return;
    if (event.target instanceof Element && event.target.closest(ESC_TAKEN) !== null) return;
    event.preventDefault();
    onOpen(null);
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
      if (event.button === MOUSE_BACK && !overlayOpen()) onOpen(null);
    },
  };

  return (
    // The episode's bar above; below it the measurement, the waves and the settings side by side (D175).
    <div
      ref={episodeRef}
      tabIndex={episode === null ? undefined : -1}
      className={cn("relative flex min-h-0 min-w-0 flex-1 flex-col outline-hidden", !active && "hidden")}
      onKeyDown={episode === null ? undefined : episodeKey}
      {...(episode === null ? {} : episodeMouse)}
    >
      {episode !== null && <EpisodeBar pair={pair} episode={episode} onOpen={onOpen} />}
      {/* The measurement on the left, the waves taking what is left; the settings on the right, with
          "Add track" at their foot. The lines between them are dragged; below 64 rem they stack (D175). */}
      <div className="@container flex min-h-0 flex-1 flex-col">
        <div className="flex min-h-0 flex-1 flex-col overflow-y-auto @min-[64rem]:flex-row @min-[64rem]:overflow-hidden">
          <div className="flex min-w-0 shrink-0 flex-col @min-[64rem]:min-h-0 @min-[64rem]:flex-1 @min-[64rem]:shrink">
            <div className="flex shrink-0 flex-col gap-2 px-6 pt-4 pb-3">
              {result === null && (
                <header className="flex flex-col gap-1">
                  <div className="flex items-start gap-3">
                    <h2 className="min-w-0 flex-1 truncate text-xl font-bold">Audio sync</h2>
                    {back !== null && <BackButton back={back} />}
                  </div>
                  <p className="text-sm text-muted-foreground">
                    Line up an audio track from another release with a video, then add it moved by the offset. Drop files on
                    the window or choose them; several of each make a list of episodes.
                  </p>
                </header>
              )}
              {model.pickError !== null && <Note text={model.pickError} tone="error" />}
              <div className="flex min-h-8 flex-wrap items-center gap-x-3 gap-y-1.5">
                {result !== null && summary !== null ? (
                  <span className="flex min-w-0 flex-1 items-start gap-2">
                    {summary.tone === "success" ? (
                      <CircleCheck className="mt-0.5 h-4 w-4 shrink-0 text-success" aria-hidden />
                    ) : (
                      <TriangleAlert className="mt-0.5 h-4 w-4 shrink-0 text-warning" aria-hidden />
                    )}
                    <span className="flex min-w-0 flex-col gap-0.5">
                      <span className={cn("text-sm font-semibold", summary.tone === "success" ? "text-success" : "text-warning")}>
                        {summary.title}
                      </span>
                      <span className="text-xs text-muted-foreground">{summary.detail}</span>
                    </span>
                  </span>
                ) : (
                  <span className="min-w-0 flex-1 text-xs text-muted-foreground">
                    No measurement yet. Measure the offset to see how the tracks line up.
                  </span>
                )}
                <Button
                  size="sm"
                  variant="ghost"
                  aria-expanded={look.chartOpen}
                  onClick={() => keepLook({ chartOpen: !look.chartOpen })}
                >
                  {look.chartOpen ? <ChevronDown aria-hidden /> : <ChevronRight aria-hidden />}
                  Offset over time
                </Button>
                <Button size="sm" disabled={measureOff !== null} onClick={() => measure()}>
                  <AudioWaveform aria-hidden />
                  {alignPhase !== null && alignPhase.phase !== "running" ? "Measure again" : "Measure offset"}
                </Button>
                {result !== null && back !== null && <BackButton back={back} />}
              </div>
              {alignPhase !== null && alignPhase.phase !== "succeeded" && (
                <JobLine phase={alignPhase} onCancel={() => align !== null && model.cancel(align.id, (message) => patchOpen({ alignError: message }))} />
              )}
              {measureOff !== null && !measuring && <Note text={measureOff} tone="muted" />}
              {result !== null && !measuring && speechChanged(result, sources) && (
                <Note text="The subtitles under “Speech from” changed: measure again to see their lines." tone="muted" />
              )}
              {alignError !== null && <Note text={alignError} tone="error" />}
              {/* The offset over time; no picture since Muxo plays the sound itself (D155). */}
              {look.chartOpen && (
                <div className="flex min-w-0 flex-col rounded-lg border bg-card px-4 pt-3">
                  {result !== null ? (
                    <OffsetChart
                      result={result}
                      fieldOffsetMs={offsetMs}
                      height={chartHeight}
                      onPick={(atMs) => showView(centerOn(atMs, 10_000, result.referenceMs))}
                    />
                  ) : (
                    <div className="flex flex-col gap-1 pb-3">
                      <span className="text-xs font-medium text-muted-foreground">Offset over time</span>
                      <div
                        className="flex items-center justify-center rounded-sm border border-dashed px-4 text-center text-sm text-muted-foreground"
                        style={{ height: chartHeight }}
                      >
                        The offset each measured window finds appears here.
                      </div>
                    </div>
                  )}
                </div>
              )}
            </div>
            {look.chartOpen && (
              <ResizeHandle
                orientation="horizontal"
                value={chartHeight}
                min={CHART_HEIGHT_MIN}
                max={CHART_HEIGHT_MAX}
                defaultValue={DEFAULT_LOOK.chartHeight}
                grow={1}
                label="Resize the offset chart"
                keyboard
                className="hidden shrink-0 @min-[64rem]:flex"
                onPreview={setChartHeightDragged}
                onCommit={(next) => {
                  setChartHeightDragged(null);
                  keepLook({ chartHeight: next });
                }}
              />
            )}
            <WaveformDock
              fillHeight
              lanes={lanes}
              view={view}
              offsetMs={offsetMs ?? result?.offsetMs ?? 0}
              ratio={facts.speed?.ratio ?? 1}
              disabled={writing}
              marking={marking}
              kept={look}
              onKeep={keepLook}
              player={{
                hear: look.hear,
                ears: look.ears,
                loop: look.looped,
                playing: player.playing,
                starting: player.starting,
                busy: player.soundBusy,
                off: player.playOff,
                error: player.error,
                onHear: setHear,
                onEars: (ears) => keepLook({ ears }),
                second: player.second,
                onLoop: setLoop,
                onPlay: player.playOrPause,
              }}
              onView={showView}
              onOffset={(ms) => typeOffset(String(ms))}
              onMarking={changeMarking}
              onRemeasure={measureOff === null ? measure : null}
            />
          </div>

          <ResizeHandle
            orientation="vertical"
            value={settingsWidth}
            min={SETTINGS_WIDTH_MIN}
            max={SETTINGS_WIDTH_MAX}
            defaultValue={DEFAULT_LOOK.settingsWidth}
            grow={-1}
            label="Resize the settings"
            keyboard
            className="hidden shrink-0 border-l @min-[64rem]:flex"
            onPreview={setSettingsWidthDragged}
            onCommit={(next) => {
              setSettingsWidthDragged(null);
              keepLook({ settingsWidth: next });
            }}
          />
          <PairSettings
            model={model}
            save={save}
            pair={pair}
            facts={facts}
            listed={episode !== null}
            look={look}
            keepLook={keepLook}
            speechPick={speechPick}
            width={settingsWidth}
          />
        </div>
      </div>
    </div>
  );
}

/** Its number in the list, the names of its files, and the way back, to the previous and to the next one. */
function EpisodeBar({ pair, episode, onOpen }: { pair: Pair; episode: Episode; onOpen: (id: number | null) => void }) {
  const { index, count, previous, following } = episode;
  return (
    <div className="flex shrink-0 flex-wrap items-center gap-2 border-b px-4 py-2">
      <Button size="sm" variant="ghost" onClick={() => onOpen(null)} title="Back to the list of episodes (Esc, mouse back button)">
        <ChevronLeft aria-hidden />
        All episodes
      </Button>
      <div className="mx-1 h-5 w-px bg-border" aria-hidden />
      <span className="shrink-0 font-mono text-xs font-semibold tabular-nums">{pair.code ?? `#${index + 1}`}</span>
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
        onClick={() => previous !== null && onOpen(previous)}
      >
        <ChevronLeft />
      </Button>
      <span className="text-xs tabular-nums text-muted-foreground">
        {index + 1} of {count}
      </span>
      <Button
        size="icon-sm"
        variant="ghost"
        aria-label="Next episode"
        title="Next episode"
        disabled={following === null}
        onClick={() => following !== null && onOpen(following)}
      >
        <ChevronRight />
      </Button>
    </div>
  );
}
