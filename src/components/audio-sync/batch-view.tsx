import { useState } from "react";
import { Plus } from "lucide-react";
import { BackButton, type BackTarget } from "@/components/back-button";
import { FIELD } from "@/components/settings/settings-form";
import { Button } from "@/components/ui/button";
import { blockedProps } from "@/lib/blocked";
import { stretchable, type Slot } from "@/lib/audio-sync";
import {
  batchBlocker,
  batchOf,
  isChecked,
  kindsOf,
  measuringNow,
  wantsMeasuring,
  writingNow,
} from "@/lib/audio-batch";
import { SELECT } from "@/components/sync-dialog";
import { cn } from "@/lib/utils";
import { AudioBatchList } from "./audio-batch-list";
import { type AudioPairs } from "./use-audio-pairs";
import { type SaveTarget } from "./use-save-target";
import { SaveAs, StretchChoice } from "./save-options";

/** The list of Audio sync with what counts for every row: the tracks, the new tracks and where they go (D150). */
export function BatchView({
  active,
  back,
  model,
  save,
  onOpen,
}: {
  active: boolean;
  back: BackTarget | null;
  model: AudioPairs;
  save: SaveTarget;
  /** Opens a row in the single view. */
  onOpen: (id: number | null) => void;
}) {
  const { names, rows, shared, setShared, pickError, setPickError, startingAll, startingWrite } = model;
  const { target, folder } = save;
  /** "Add tracks to N files" asks before replacing the references (D151). */
  const [askingAll, setAskingAll] = useState(false);
  const writingAny = rows.some((r) => r.facts.mergePhase?.phase === "running");
  // "Add tracks to N files" (D151): the ticked rows ready to write, one job each, in list order.
  const batch = batchOf(rows, target, folder);
  function addAll() {
    setAskingAll(false);
    void model.mergeAll(batch.ready, target, folder);
  }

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
          onChange={(event) => model.setKind(slot, event.target.value === "" ? null : event.target.value)}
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
          onChange={(event) => setShared({ ...shared, addKind: event.target.value === "" ? null : event.target.value })}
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
      <SaveAs
        save={save}
        shown={target}
        blocked={null}
        disabled={writingAny}
        nearFile={null}
        onTarget={() => setAskingAll(false)}
        onError={setPickError}
      />
      {rows.some((r) => stretchable(r.facts.result)) && (
        <span className="flex flex-wrap items-center gap-2" title="For the episodes that run at another speed">
          <span className="text-xs text-muted-foreground">Stretch</span>
          <StretchChoice shared={shared} disabled={writingAny} onShared={setShared} />
        </span>
      )}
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
          <Button size="sm" autoFocus onClick={() => addAll()}>
            Replace
          </Button>
          <Button size="sm" variant="ghost" onClick={() => setAskingAll(false)}>
            Cancel
          </Button>
        </span>
      ) : (
        <Button
          size="sm"
          {...blockedProps(
            addAllOff,
            `Add tracks to ${ready} ${ready === 1 ? "file" : "files"}`,
            "Adds the tracks of the ticked episodes, one after the other",
            "default",
          )}
          onClick={() => {
            if (addAllOff !== null) return;
            if (target === "replaceSource") setAskingAll(true);
            else addAll();
          }}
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
        header={
          <header className="flex flex-col gap-1">
            <div className="flex items-start gap-3">
              <h2 className="min-w-0 flex-1 truncate text-xl font-bold">Audio sync</h2>
              {back !== null && <BackButton back={back} />}
            </div>
            <p className="text-sm text-muted-foreground">
              The references and the other releases, paired by episode. Measure all, then open each episode to check it
              and add its track.
            </p>
          </header>
        }
        rows={rows}
        error={pickError}
        trackBar={trackBar}
        writeBar={writeBar}
        checkedOf={(row) => isChecked(row.pair, row.facts)}
        blockedOf={(row) => batchBlocker(row.pair, row.facts, target, folder)}
        trackPickOf={model.trackPickOf}
        measureAllOff={measureAllOff}
        busyAny={rows.some((r) => measuringNow(r.facts) || writingNow(r.facts))}
        clearOff={writingAny ? "A track is being added; wait for it to end." : null}
        onAdd={(slot) => void model.pickMany(slot)}
        onClear={(slot) => {
          model.clearGroup(slot);
          onOpen(null);
        }}
        onMeasureAll={() => void model.measureAll()}
        onStop={model.stopAll}
        onOpen={onOpen}
        onTick={(id, on) => model.patch(id, () => ({ checked: on }))}
        onTickAll={model.tickAll}
        onTrack={model.setRowTrack}
      />
    </div>
  );
}
