import { useState, type CSSProperties } from "react";
import { ChevronDown, ChevronRight, CircleCheck, FolderOpen, Plus, RotateCcw, TriangleAlert } from "lucide-react";
import { commands, type AudioSyncLook_Serialize, type MergeTarget, type Track_Serialize } from "@/bindings";
import { FIELD, SettingRow, SettingsSection } from "@/components/settings/settings-form";
import { Button } from "@/components/ui/button";
import {
  formatOffset,
  newTrackSummary,
  replaceBlocker,
  replaceQuestion,
  resultSummary,
  speedWords,
  stretchable,
  stretchSummary,
  targetText,
  trackOptions,
  writeBlocker,
  writeWarning,
  type Slot,
} from "@/lib/audio-sync";
import { DEFAULT_LOOK } from "@/lib/audio-view";
import { confidenceOf, dropGroup, isChecked, type Pair, type PairFacts, type PairState } from "@/lib/audio-batch";
import { SELECT } from "@/components/sync-dialog";
import { messageOf, unwrap } from "@/lib/backend";
import { cn } from "@/lib/utils";
import { CHECKBOX } from "@/components/tri-box";
import { FileSlot, type SpeechPick } from "./file-slot";
import { type AudioPairs } from "./use-audio-pairs";
import { type SaveTarget } from "./use-save-target";
import { SaveAs, StretchChoice } from "./save-options";
import { JobLine, Note } from "./job-line";

/**
 * The settings beside the waves (D175): the two files, the new track, and "Add track" at the foot,
 * which stays in sight while they scroll (D149).
 */
export function PairSettings({
  model,
  save,
  pair,
  facts,
  listed,
  look,
  keepLook,
  speechPick,
  width,
}: {
  model: AudioPairs;
  save: SaveTarget;
  pair: Pair;
  facts: PairFacts;
  /** An episode of the list, not the only pair. */
  listed: boolean;
  look: AudioSyncLook_Serialize;
  keepLook: (change: Partial<AudioSyncLook_Serialize>) => void;
  speechPick: (slot: Slot) => SpeechPick;
  /** In pixels, where there is room for it beside the waves. */
  width: number;
}) {
  const { names, shared, setShared, patch } = model;
  const { reference, other, referenceTrack, otherTrack, addTrack, result, measured, offsetShown, offsetMs } = facts;
  const { mergePhase, otherKey, language, name } = facts;
  const slots = { reference: pair.reference, other: pair.other };
  const patchOpen = (change: Partial<PairState>) => patch(pair.id, () => change);
  /** "Add track" asks before replacing the reference. */
  const [asking, setAsking] = useState(false);

  const typeOffset = (text: string) => patchOpen({ offset: { text, edited: true } });
  const typeField = (change: { language?: string; name?: string }) =>
    patchOpen({ fields: { key: otherKey, language, name, ...change } });

  const notReplaceable = replaceBlocker(slots.reference);
  const shownTarget: MergeTarget = notReplaceable === null ? save.target : "newFile";
  const writing = mergePhase?.phase === "running";
  // The track added in the open episode (D156): chosen here, as for all, or as measured.
  const addOptions = other.tracks === null ? [] : trackOptions(other.tracks, names);
  const addChosen = pair.state.addChoice;
  const addValue =
    facts.addUse.own && addChosen !== null ? String(addChosen.id) : shared.addKind !== null ? "all" : "measured";

  /** The track added in the open episode: a track, the measured one, or `null` to follow the choice for all (D156). */
  function setAddTrack(track: number | "measured" | null) {
    if (slots.other === null) return;
    patchOpen({ addChoice: track === null ? null : { path: slots.other, id: track } });
  }

  const next = dropGroup(model.pairs);
  // The files stay open while one is missing or cannot be read: there they are chosen (D175).
  const filesMissing = slots.reference === null || slots.other === null || reference.error !== null || other.error !== null;
  const filesShown = filesMissing || look.filesOpen;
  const trackLabel = (tracks: readonly Track_Serialize[] | null, id: number | null) =>
    (tracks === null ? undefined : trackOptions(tracks, names).find((option) => option.id === id)?.label) ?? "no track";

  return (
    <aside
      aria-label="Settings"
      className="flex w-full shrink-0 flex-col border-t @min-[64rem]:w-(--settings-width) @min-[64rem]:border-t-0"
      style={{ "--settings-width": `${width}px` } as CSSProperties}
    >
      <div className="flex flex-col gap-4 px-4 py-3 [scrollbar-gutter:stable] @min-[64rem]:min-h-0 @min-[64rem]:flex-1 @min-[64rem]:overflow-y-auto">
        <div className="flex items-center gap-2">
          <button
            type="button"
            aria-expanded={filesShown}
            // Kept open while a file is missing; it stays reachable to say so (G5).
            aria-disabled={filesMissing || undefined}
            title={filesMissing ? "Open while a file is missing" : undefined}
            onClick={() => {
              if (!filesMissing) keepLook({ filesOpen: !look.filesOpen });
            }}
            className="-mx-1 flex items-center gap-1.5 rounded-md px-1 text-2xs font-semibold tracking-wider text-muted-foreground uppercase hover:text-foreground focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring aria-disabled:cursor-default aria-disabled:hover:text-muted-foreground"
          >
            {filesShown ? <ChevronDown className="h-3.5 w-3.5" aria-hidden /> : <ChevronRight className="h-3.5 w-3.5" aria-hidden />}
            Files
          </button>
          <span className="flex-1" />
          <Button
            size="sm"
            variant="ghost"
            className="h-7 px-2 text-xs"
            title="The default sizes, the chart and the files shown"
            onClick={() =>
              keepLook({
                settingsWidth: DEFAULT_LOOK.settingsWidth,
                chartHeight: DEFAULT_LOOK.chartHeight,
                chartOpen: DEFAULT_LOOK.chartOpen,
                filesOpen: DEFAULT_LOOK.filesOpen,
              })
            }
          >
            <RotateCcw aria-hidden />
            Reset layout
          </Button>
        </div>
        {!filesShown && (
          <div className="-mt-2 flex min-w-0 flex-col gap-0.5 text-xs text-muted-foreground">
            <span className="truncate" title={slots.reference ?? undefined}>
              Reference · {trackLabel(reference.tracks, referenceTrack)}
            </span>
            <span className="truncate" title={slots.other ?? undefined}>
              Other release · {trackLabel(other.tracks, otherTrack)}
            </span>
          </div>
        )}
        {filesShown && (
          <>
            <FileSlot
              compact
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
              onPick={() => void model.pick(pair.id, "reference")}
              onTrack={(id) => model.setRowTrack(pair.id, "reference", id)}
              followAll={
                listed
                  ? {
                      on: !facts.referenceUse.own,
                      kindMissing: facts.referenceUse.kindMissing,
                      onFollow: () => model.setRowTrack(pair.id, "reference", null),
                    }
                  : undefined
              }
            />
            <FileSlot
              compact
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
              onPick={() => void model.pick(pair.id, "other")}
              onTrack={(id) => model.setRowTrack(pair.id, "other", id)}
              followAll={
                listed
                  ? {
                      on: !facts.otherUse.own,
                      kindMissing: facts.otherUse.kindMissing,
                      onFollow: () => model.setRowTrack(pair.id, "other", null),
                    }
                  : undefined
              }
            />
          </>
        )}

        <SettingsSection title="New track">
          <SettingRow
            name="Track"
            stacked
            hint="Written into the reference. The offset holds for the whole file, so another track of it can be added."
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
            hint="In milliseconds. Positive delays the added track; negative starts it earlier and cuts off what would come before the start. The waves below move it in steps."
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
          <SettingRow name="Language and name" stacked hint="Empty keeps the track's own.">
            <div className="flex items-center gap-2">
              <input
                type="text"
                spellCheck={false}
                aria-label="Language of the new track"
                placeholder="de, en, pt-BR"
                maxLength={35}
                className={cn(FIELD, "w-28 font-mono")}
                disabled={writing}
                value={language}
                onChange={(event) => typeField({ language: event.target.value })}
              />
              <input
                type="text"
                aria-label="Name of the new track"
                placeholder="Name"
                maxLength={200}
                className={cn(FIELD, "min-w-0 flex-1")}
                disabled={writing}
                value={name}
                onChange={(event) => typeField({ name: event.target.value })}
              />
            </div>
          </SettingRow>
          <SettingRow
            name="Save as"
            stacked
            hint={
              slots.reference === null
                ? "Choose the reference first."
                : targetText(shownTarget, save.folder, slots.reference, save.outputDir)
            }
          >
            <SaveAs
              save={save}
              shown={shownTarget}
              blocked={notReplaceable}
              disabled={writing}
              nearFile={slots.reference}
              onTarget={() => setAsking(false)}
              onError={(message) => patchOpen({ mergeError: message })}
            />
          </SettingRow>
          {result !== null && stretchable(result) && (
            <SettingRow
              name="Speed"
              stacked
              hint={
                facts.stretching
                  ? "The track is stretched to the reference's speed and re-encoded, so it fits from start to end. Pitch and format count for every episode."
                  : "The track is only moved: it fits at one place and drifts apart from there."
              }
            >
              <label className="flex items-center gap-2 text-sm">
                <input
                  type="checkbox"
                  className={CHECKBOX}
                  disabled={writing}
                  checked={facts.stretching}
                  onChange={(event) => patchOpen({ stretchOff: !event.target.checked })}
                />
                Stretch {speedWords(result)}
              </label>
              {facts.stretching && (
                <div className="flex flex-wrap items-center gap-2">
                  <StretchChoice shared={shared} disabled={writing} onShared={setShared} />
                </div>
              )}
            </SettingRow>
          )}
        </SettingsSection>
      </div>
      <AddTrackBar
        model={model}
        save={save}
        pair={pair}
        facts={facts}
        ticks={listed}
        shownTarget={shownTarget}
        asking={asking}
        onAsking={setAsking}
      />
    </aside>
  );
}

/** What "Add track" writes, how far the measurement can be trusted, and the job once it runs (D149). */
function AddTrackBar({
  model,
  save,
  pair,
  facts,
  ticks,
  shownTarget,
  asking,
  onAsking: setAsking,
}: {
  model: AudioPairs;
  save: SaveTarget;
  pair: Pair;
  facts: PairFacts;
  /** An episode of the list has "Checked" for "Add tracks to N files" (D151). */
  ticks: boolean;
  shownTarget: MergeTarget;
  asking: boolean;
  onAsking: (asking: boolean) => void;
}) {
  const { folder } = save;
  const { addTrack, result, offsetMs, mergePhase, language, name } = facts;
  const { merge, mergeError } = pair.state;
  const slots = { reference: pair.reference, other: pair.other };
  const writing = mergePhase?.phase === "running";
  const patchOpen = (change: Partial<PairState>) => model.patch(pair.id, () => change);
  const summary = result === null ? null : resultSummary(result, facts.stretching);
  const confidence = result === null ? null : confidenceOf(result);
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
  // The question stands only while the reference can still be replaced.
  const askingNow = asking && shownTarget === "replaceSource";
  const question = slots.reference === null ? "" : replaceQuestion(slots.reference);
  const warning = writeWarning(result, facts.stretching);
  // What "Add track" writes, in the bar that stays in sight (D149).
  const trackSummary =
    slots.reference === null
      ? "Choose the files and measure; the track is added from here."
      : newTrackSummary({
          offsetMs,
          language,
          name,
          target: shownTarget,
          folder,
          stretch: result !== null && facts.speed !== null ? stretchSummary(result, facts.speed) : null,
        });

  function add() {
    if (writeOff === null) void model.startMerge(pair, facts, shownTarget, folder);
  }

  function reveal(job: number) {
    unwrap(() => commands.revealAudioMerged(job), "The folder could not be opened").catch((e: unknown) =>
      patchOpen({ mergeError: messageOf(e) }),
    );
  }

  return (
    <div className="flex shrink-0 flex-col gap-1.5 border-t bg-card px-4 py-2">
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
        {ticks && (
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
                add();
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
            onClick={() => (shownTarget === "replaceSource" ? setAsking(true) : add())}
          >
            <Plus aria-hidden />
            Add track
          </Button>
        )}
        {mergePhase !== null && (
          <JobLine
            phase={mergePhase}
            onCancel={() => merge !== null && model.cancel(merge.id, (message) => patchOpen({ mergeError: message }))}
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
  );
}
