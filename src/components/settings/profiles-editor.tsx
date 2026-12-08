import { type ReactNode, useEffect, useState } from "react";
import { ChevronRight, ChevronsDownUp, ChevronsUpDown, CircleAlert, Info, Plus, X } from "lucide-react";
import type {
  ConditionKind,
  ConditionLanguage,
  LanguageRef,
  Profile_Serialize,
  RuleSet_Serialize,
  SubtitleKind,
  Unlisted,
  WhenMet,
} from "@/bindings";
import { Button } from "@/components/ui/button";
import { useCollapsedProfiles } from "@/hooks/use-collapsed-profiles";
import { LINKED_FRAME } from "@/lib/linked";
import {
  CONDITION_KINDS,
  SUBTITLE_KINDS,
  codeOf,
  conditionCodeOf,
  conditionText,
  defaultOf,
  differsFromDefault,
  foldedAfter,
  foldedRenamed,
  hasFallback,
  isFolded,
  moveItem,
  newAudioCondition,
  newAudioSlot,
  newProfile,
  newSubtitleCondition,
  newSubtitleSlot,
  profileSummary,
  removeAt,
  replaceAt,
  withDefaultSlot,
  withSlotEnabled,
  withSubtitleKind,
} from "@/lib/rule-draft";
import { profileAnchor } from "@/lib/reason-source";
import { cn } from "@/lib/utils";
import { ChipList } from "./chip-list";
import { ItemActions, type Update } from "./list-controls";
import { ChangedDot, FIELD, ResetButton, SegmentedControl, SettingRow, SettingsSection } from "./settings-form";

/** What happens to audio and subtitle tracks no slot of the profile takes (D138). */
const UNLISTED_CHOICES: { value: Unlisted; label: string }[] = [
  { value: "keep", label: "Keep" },
  { value: "disable", label: "Disable" },
  { value: "remove", label: "Remove" },
];

const UNLISTED_HINTS: Record<Unlisted, string> = {
  keep: "Audio and subtitle tracks that match no slot of the profile stay, after the tracks the slots take.",
  disable:
    "Audio and subtitle tracks that match no slot of the profile stay, after the tracks the slots take, but switched off: Enabled and Default off, so players skip them. One audio track always stays on.",
  remove: "Audio and subtitle tracks that match no slot of the profile leave the file. One audio track always stays.",
};

/** What a slot's met condition does to its tracks (D139). */
const WHEN_MET_CHOICES: { value: WhenMet; label: string }[] = [
  { value: "remove", label: "Remove" },
  { value: "disable", label: "Disable" },
];

/** The language of a slot: the file's original language or a code. */
function SlotLanguage({
  value,
  label,
  disabled,
  dimmed,
  onChange,
}: {
  value: LanguageRef;
  label: string;
  disabled: boolean;
  /** The slot is switched off (D139): shown pale, still editable. */
  dimmed: boolean;
  onChange: (value: LanguageRef) => void;
}) {
  const code = codeOf(value);
  return (
    <span className={cn("flex items-center gap-1.5", dimmed && SWITCHED_OFF)}>
      <select
        aria-label={`${label}: language`}
        className={FIELD}
        disabled={disabled}
        value={code === null ? "original" : "code"}
        onChange={(event) => onChange(event.target.value === "original" ? "original" : { code: "" })}
      >
        <option value="original">Original language</option>
        <option value="code">Language code</option>
      </select>
      {code === null ? (
        // Holds the code field's place, so the fields after it line up from row to row.
        <span aria-hidden className="w-20 shrink-0" />
      ) : (
        <input
          type="text"
          aria-label={`${label}: language code`}
          placeholder="e.g. de"
          className={`${FIELD} w-20`}
          disabled={disabled}
          value={code}
          onChange={(event) => onChange({ code: event.target.value })}
        />
      )}
    </span>
  );
}

/** A checkbox in a slot's row: Enabled or Default; `title` says what it does or why it is off. */
function SlotBox({
  text,
  checked,
  label,
  disabled,
  title,
  onChange,
}: {
  text: string;
  checked: boolean;
  label: string;
  disabled: boolean;
  title?: string;
  onChange: (checked: boolean) => void;
}) {
  return (
    <label
      className={cn("flex shrink-0 items-center gap-1.5 text-xs", disabled && "text-muted-foreground")}
      title={title}
    >
      <input
        type="checkbox"
        className="size-4 accent-primary"
        aria-label={`${label}: ${text.toLowerCase()}`}
        checked={checked}
        disabled={disabled}
        onChange={(event) => onChange(event.target.checked)}
      />
      {text}
    </label>
  );
}

/** How the fields of a switched-off slot look (D139): pale, but still editable. */
const SWITCHED_OFF = "opacity-60";

const ENABLED_TITLE = "Off: the slot keeps its tracks in their place, but switched off (Enabled and Default off)";
const NO_DEFAULT_TITLE = "A switched-off slot is never the Default slot";
const BEST_ONLY_TITLE =
  "On: of the slot's main tracks with the same title apart from codec and channels, a worse copy goes (AC3 5.1 next to DTS-HD MA 5.1). A 2.0 track next to a 5.1 one stays.";

/** Which slots show their conditions (D137), as "<list>-<slot>" keys: kept until Muxo restarts. */
let openSlotKeys: readonly string[] = [];

function useOpenSlots(): [readonly string[], (key: string, open: boolean) => void] {
  const [open, setOpen] = useState(openSlotKeys);
  const set = (key: string, on: boolean) => {
    const rest = openSlotKeys.filter((k) => k !== key);
    openSlotKeys = on ? [...rest, key] : rest;
    setOpen(openSlotKeys);
  };
  return [open, set];
}

/** The language a condition names: the slot's own, the original language or a code. */
function ConditionLanguageField({
  value,
  label,
  disabled,
  onChange,
}: {
  value: ConditionLanguage;
  label: string;
  disabled: boolean;
  onChange: (value: ConditionLanguage) => void;
}) {
  const code = conditionCodeOf(value);
  return (
    <span className="flex items-center gap-1.5">
      <select
        aria-label={`${label}: language`}
        className={FIELD}
        disabled={disabled}
        value={typeof value === "object" ? "code" : value}
        onChange={(event) => {
          const mode = event.target.value;
          onChange(mode === "slot" || mode === "original" ? mode : { code: "" });
        }}
      >
        <option value="slot">Same language</option>
        <option value="original">Original language</option>
        <option value="code">Language code</option>
      </select>
      {code === null ? (
        // Holds the code field's place, so the fields after it line up from row to row.
        <span aria-hidden className="w-20 shrink-0" />
      ) : (
        <input
          type="text"
          aria-label={`${label}: language code`}
          placeholder="e.g. de"
          className={`${FIELD} w-20`}
          disabled={disabled}
          value={code}
          onChange={(event) => onChange({ code: event.target.value })}
        />
      )}
    </span>
  );
}

/**
 * The slot's conditions as chips, with a chevron: one button that opens and closes the list under
 * the row (mockup C2, D137). Without conditions it says "Conditions", so there is a way in.
 */
function ConditionsButton({
  texts,
  label,
  open,
  controls,
  dimmed,
  onToggle,
}: {
  texts: string[];
  label: string;
  open: boolean;
  controls: string;
  /** The slot is switched off (D139): shown pale, still usable. */
  dimmed: boolean;
  onToggle: () => void;
}) {
  return (
    <button
      type="button"
      aria-expanded={open}
      aria-controls={controls}
      aria-label={`Conditions of ${label}: ${texts.length === 0 ? "none" : texts.join(", ")}`}
      title={open ? "Close the conditions" : "Conditions: keep the tracks only if the file keeps none of these"}
      className={cn(
        "flex min-w-0 flex-wrap items-center gap-1 rounded-md px-1 py-0.5 hover:bg-muted focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring",
        dimmed && SWITCHED_OFF,
      )}
      onClick={onToggle}
    >
      {texts.length === 0 ? (
        <span className="text-2xs text-muted-foreground">Conditions</span>
      ) : (
        texts.map((text, i) => (
          <span
            key={i}
            className="inline-flex h-6 items-center rounded-pill border bg-card px-2.5 text-2xs font-medium text-foreground/80"
          >
            {text}
          </span>
        ))
      )}
      <ChevronRight
        aria-hidden
        className={cn("size-4 shrink-0 text-muted-foreground motion-safe:transition-transform", open && "rotate-90")}
      />
    </button>
  );
}

/**
 * The sentence over a slot's conditions. A switched-off slot keeps its tracks off whatever the
 * conditions say (D139): they can only remove them, so with Disable they change nothing.
 */
function conditionsIntro(any: boolean, enabled: boolean, whenMet: WhenMet): string {
  if (!enabled) {
    if (!any) return "No conditions: the slot keeps its tracks, switched off.";
    return whenMet === "disable"
      ? "The slot is switched off, so its tracks stay off and these conditions change nothing. Switch the slot on to use them."
      : "The slot is switched off, so its tracks stay off. If the file keeps one of these, they are removed:";
  }
  if (!any) return "No conditions: the slot always keeps its tracks.";
  return whenMet === "disable"
    ? "Keep the tracks switched on only if the file keeps none of these:"
    : "Keep the tracks only if the file keeps none of these:";
}

/**
 * The open list of a slot's conditions: language, the kind for subtitles, remove, add; with
 * conditions, also what a met one does to the slot's tracks (D139).
 */
function SlotConditions({
  id,
  label,
  languages,
  whenMet,
  enabled,
  disabled,
  kindField,
  onLanguage,
  onRemove,
  onAdd,
  onWhenMet,
}: {
  id: string;
  label: string;
  languages: ConditionLanguage[];
  whenMet: WhenMet;
  /** The slot's Enabled: switched off, its tracks stay off whatever the conditions say. */
  enabled: boolean;
  disabled: boolean;
  /** The kind of condition `index` (subtitles only). */
  kindField?: (index: number, label: string) => ReactNode;
  onLanguage: (index: number, language: ConditionLanguage) => void;
  onRemove: (index: number) => void;
  onAdd: () => void;
  onWhenMet: (whenMet: WhenMet) => void;
}) {
  return (
    <div id={id} className="mb-1 ml-7 flex flex-col gap-1.5 rounded-md bg-muted/40 px-2.5 py-2">
      <p className="text-2xs text-muted-foreground">{conditionsIntro(languages.length > 0, enabled, whenMet)}</p>
      {languages.length > 0 && (
        <ul className="flex flex-col gap-1">
          {languages.map((language, i) => {
            const what = `condition ${i + 1} of ${label}`;
            return (
              <li key={i} className="flex flex-wrap items-center gap-2 text-xs">
                <span className="text-muted-foreground">no</span>
                <ConditionLanguageField
                  value={language}
                  label={what}
                  disabled={disabled}
                  onChange={(value) => onLanguage(i, value)}
                />
                {kindField?.(i, what)}
                <Button
                  size="icon"
                  variant="ghost"
                  className="size-7"
                  aria-label={`Remove ${what}`}
                  title="Remove"
                  disabled={disabled}
                  onClick={() => onRemove(i)}
                >
                  <X aria-hidden />
                </Button>
              </li>
            );
          })}
        </ul>
      )}
      <Button size="sm" variant="outline" className="h-7 self-start px-2 text-xs" disabled={disabled} onClick={onAdd}>
        <Plus aria-hidden />
        Add condition
      </Button>
      {languages.length > 0 && (
        <div className="flex flex-wrap items-center gap-2 text-xs">
          <span className="text-muted-foreground">If one is kept:</span>
          <SegmentedControl
            value={whenMet}
            options={WHEN_MET_CHOICES}
            label={`${label}: if one is kept`}
            disabled={disabled}
            onChange={onWhenMet}
          />
        </div>
      )}
    </div>
  );
}

/**
 * One profile as a card of its own (style guide "Klappkarte"): the header in the card with the
 * fold button, number and name as its title; folded, the header sums the profile up in one line.
 */
function ProfileEditor({
  profile,
  index,
  count,
  disabled,
  folded,
  onFold,
  onChange,
  onRename,
  onMove,
  defaults,
  onRemove,
}: {
  profile: Profile_Serialize;
  index: number;
  count: number;
  disabled: boolean;
  folded: boolean;
  onFold: (fold: boolean) => void;
  defaults: RuleSet_Serialize | null;
  onChange: Update<Profile_Serialize>;
  onRename: (name: string) => void;
  onMove: (delta: -1 | 1) => void;
  onRemove: () => void;
}) {
  const name = profile.name.trim() === "" ? `Profile ${index + 1}` : profile.name;
  const audioGroup = `audio-${index}`;
  const subtitleGroup = `subtitles-${index}`;
  const bodyId = `profile-body-${index}`;
  const original = defaultOf(profile, defaults);
  const changed = differsFromDefault(profile, defaults);
  const summary = profileSummary(profile);
  return (
    <section
      // A reason in the track table links here (D54); framed for a moment then, like a section.
      id={profileAnchor(index)}
      className={cn(
        // overflow-hidden keeps the header's tint inside the rounded corners; the linked frame is
        // the section's own ring, outside, so it is not clipped.
        "scroll-mt-4 overflow-hidden rounded-lg border bg-card ring-offset-4 ring-offset-background",
        LINKED_FRAME,
      )}
    >
      {/* Grey, not the accent: it sets the header apart from the slots without meaning "selected". */}
      <div className={cn("flex min-h-11 items-center gap-2 bg-muted/50 py-1.5 pl-1.5 pr-2", !folded && "border-b")}>
        <Button
          size="icon"
          variant="ghost"
          className="size-7 shrink-0"
          aria-expanded={!folded}
          aria-controls={bodyId}
          aria-label={`${folded ? "Expand" : "Collapse"} profile ${name}`}
          title={folded ? "Expand" : "Collapse"}
          onClick={() => onFold(!folded)}
        >
          <ChevronRight className={cn("motion-safe:transition-transform", !folded && "rotate-90")} aria-hidden />
        </Button>
        <h3 className="flex min-w-0 flex-1 items-center gap-2">
          <span className="text-sm tabular-nums text-muted-foreground">{index + 1}.</span>
          <input
            type="text"
            aria-label={`Name of profile ${index + 1}`}
            className={cn(FIELD, "h-8 w-56 shrink-0 text-base font-semibold")}
            disabled={disabled}
            value={profile.name}
            onChange={(event) => onRename(event.target.value)}
          />
          {profile.originalLanguages.length === 0 && (
            <span className="shrink-0 rounded-pill bg-muted px-1.5 text-2xs font-medium">Fallback</span>
          )}
          <ChangedDot hidden={!changed} />
          {folded && (
            <span className="min-w-0 truncate text-xs font-normal text-muted-foreground" title={summary}>
              {summary}
            </span>
          )}
        </h3>
        <span className="flex shrink-0 items-center gap-1">
          {/* Always there, unseen while unchanged, so the header does not move (D26). */}
          <ResetButton
            name={`profile ${name}`}
            disabled={disabled}
            onReset={changed && original ? () => onChange(() => original) : null}
          />
          <ItemActions
            group="profile"
            index={index}
            count={count}
            label={`profile ${name}`}
            disabled={disabled}
            onMove={onMove}
            onRemove={onRemove}
          />
        </span>
      </div>
      {!folded && (
        <div id={bodyId} className="divide-y divide-border px-4">
          <ProfileRows
            profile={profile}
            name={name}
            audioGroup={audioGroup}
            subtitleGroup={subtitleGroup}
            disabled={disabled}
            onChange={onChange}
          />
        </div>
      )}
    </section>
  );
}

/** The rows of an open profile: its languages, audio slots and subtitle slots. */
function ProfileRows({
  profile,
  name,
  audioGroup,
  subtitleGroup,
  disabled,
  onChange,
}: {
  profile: Profile_Serialize;
  name: string;
  audioGroup: string;
  subtitleGroup: string;
  disabled: boolean;
  onChange: Update<Profile_Serialize>;
}) {
  const [openSlots, setSlotOpen] = useOpenSlots();
  return (
    <>
      <SettingRow
        name="Original languages"
        hint="Files with one of these original languages use this profile. None: all other files, also those whose original language is unknown."
        stacked
      >
        <ChipList
          values={profile.originalLanguages}
          label={`original languages of ${name}`}
          placeholder="Add, e.g. ja"
          emptyText="All other languages"
          disabled={disabled}
          onChange={(codes) => onChange((p) => ({ ...p, originalLanguages: codes }))}
        />
      </SettingRow>
      <SettingRow
        name="Audio, in this order"
        hint="Each slot keeps the matching audio tracks in this order. The first kept track on the Default slot becomes the default track; one slot can be the Default slot, or none. A slot with conditions keeps its tracks only while the file keeps no audio track they name (commentary does not count); otherwise it removes them or switches them off. Conditions can only switch tracks off or remove them, never on. A slot with Enabled on switches its tracks on, also those the file switched off; with Enabled off it keeps them in their place, but switched off, and is never the Default slot. With Best only, a worse copy of the same sound goes: same title apart from codec and channels, at most as many channels, a worse or equal format (lossless, then Atmos or DTS:X, then DTS, E-AC-3, AC-3, AAC); a stereo or mono track only goes next to one with the same channels. One audio track always stays on."
        stacked
      >
        <ol className="flex flex-col gap-1">
          {profile.audio.map((slot, slotIndex) => {
            const label = `audio slot ${slotIndex + 1} of ${name}${slot.enabled ? "" : " (switched off)"}`;
            const key = `${audioGroup}-${slotIndex}`;
            const open = openSlots.includes(key);
            const setSlot = (next: typeof slot) =>
              onChange((p) => ({ ...p, audio: replaceAt(p.audio, slotIndex, next) }));
            const setConditions = (conditions: typeof slot.conditions) => setSlot({ ...slot, conditions });
            return (
              <li key={slotIndex} className="flex flex-col gap-1">
                <div className="flex flex-wrap items-center gap-2">
                  <span
                    className={cn(
                      "w-5 text-right text-xs tabular-nums text-muted-foreground",
                      !slot.enabled && SWITCHED_OFF,
                    )}
                  >
                    {slotIndex + 1}.
                  </span>
                  <SlotLanguage
                    value={slot.language}
                    label={label}
                    disabled={disabled}
                    dimmed={!slot.enabled}
                    onChange={(language) =>
                      onChange((p) => ({ ...p, audio: replaceAt(p.audio, slotIndex, { ...slot, language }) }))
                    }
                  />
                  <SlotBox
                    text="Enabled"
                    checked={slot.enabled}
                    label={label}
                    disabled={disabled}
                    title={ENABLED_TITLE}
                    onChange={(enabled) => setSlot(withSlotEnabled(slot, enabled))}
                  />
                  <SlotBox
                    text="Default"
                    checked={slot.default}
                    label={label}
                    disabled={disabled || !slot.enabled}
                    title={slot.enabled ? undefined : NO_DEFAULT_TITLE}
                    onChange={(checked) =>
                      onChange((p) => ({ ...p, audio: withDefaultSlot(p.audio, slotIndex, checked) }))
                    }
                  />
                  <SlotBox
                    text="Best only"
                    checked={slot.bestOnly}
                    label={label}
                    disabled={disabled}
                    title={BEST_ONLY_TITLE}
                    onChange={(bestOnly) => setSlot({ ...slot, bestOnly })}
                  />
                  <ConditionsButton
                    texts={slot.conditions.map((c) => conditionText(c, slot.language))}
                    label={label}
                    open={open}
                    controls={`${key}-conditions`}
                    dimmed={!slot.enabled}
                    onToggle={() => setSlotOpen(key, !open)}
                  />
                  <span className="ml-auto">
                    <ItemActions
                      group={audioGroup}
                      index={slotIndex}
                      count={profile.audio.length}
                      label={label}
                      disabled={disabled}
                      onMove={(delta) => onChange((p) => ({ ...p, audio: moveItem(p.audio, slotIndex, delta) }))}
                      onRemove={() => onChange((p) => ({ ...p, audio: removeAt(p.audio, slotIndex) }))}
                    />
                  </span>
                </div>
                {open && (
                  <SlotConditions
                    id={`${key}-conditions`}
                    label={label}
                    languages={slot.conditions.map((c) => c.language)}
                    whenMet={slot.whenMet}
                    enabled={slot.enabled}
                    disabled={disabled}
                    onWhenMet={(whenMet) => setSlot({ ...slot, whenMet })}
                    onLanguage={(i, language) => setConditions(replaceAt(slot.conditions, i, { language }))}
                    onRemove={(i) => setConditions(removeAt(slot.conditions, i))}
                    onAdd={() => setConditions([...slot.conditions, newAudioCondition()])}
                  />
                )}
              </li>
            );
          })}
        </ol>
        <Button
          size="sm"
          variant="outline"
          className="h-7 self-start px-2 text-xs"
          disabled={disabled}
          onClick={() => onChange((p) => ({ ...p, audio: [...p.audio, newAudioSlot()] }))}
        >
          <Plus aria-hidden />
          Add audio slot
        </Button>
      </SettingRow>
      <SettingRow
        name="Subtitles, in this order"
        hint="Each slot keeps the matching subtitles of its kind in this order. The first kept subtitle on the Default slot becomes the default track; one slot can be the Default slot, or none. A slot with conditions keeps its subtitles only while the file keeps none of the subtitles they name, otherwise it removes them or switches them off; an SDH slot starts with “no Full” in its own language. Conditions can only switch tracks off or remove them, never on. A slot with Enabled on switches its subtitles on, also those the file switched off; with Enabled off it keeps them in their place, but switched off, and is never the Default slot."
        stacked
      >
        <ol className="flex flex-col gap-1">
          {profile.subtitles.map((slot, slotIndex) => {
            const label = `subtitle slot ${slotIndex + 1} of ${name}${slot.enabled ? "" : " (switched off)"}`;
            const key = `${subtitleGroup}-${slotIndex}`;
            const open = openSlots.includes(key);
            const setSlot = (next: typeof slot) =>
              onChange((p) => ({ ...p, subtitles: replaceAt(p.subtitles, slotIndex, next) }));
            const setConditions = (conditions: typeof slot.conditions) => setSlot({ ...slot, conditions });
            return (
              <li key={slotIndex} className="flex flex-col gap-1">
                <div className="flex flex-wrap items-center gap-2">
                  <span
                    className={cn(
                      "w-5 text-right text-xs tabular-nums text-muted-foreground",
                      !slot.enabled && SWITCHED_OFF,
                    )}
                  >
                    {slotIndex + 1}.
                  </span>
                  <SlotLanguage
                    value={slot.language}
                    label={label}
                    disabled={disabled}
                    dimmed={!slot.enabled}
                    onChange={(language) =>
                      onChange((p) => ({ ...p, subtitles: replaceAt(p.subtitles, slotIndex, { ...slot, language }) }))
                    }
                  />
                  <select
                    aria-label={`${label}: kind`}
                    className={cn(FIELD, !slot.enabled && SWITCHED_OFF)}
                    disabled={disabled}
                    value={slot.kind}
                    onChange={(event) =>
                      onChange((p) => ({
                        ...p,
                        subtitles: replaceAt(
                          p.subtitles,
                          slotIndex,
                          withSubtitleKind(slot, event.target.value as SubtitleKind),
                        ),
                      }))
                    }
                  >
                    {SUBTITLE_KINDS.map((kind) => (
                      <option key={kind.value} value={kind.value}>
                        {kind.label}
                      </option>
                    ))}
                  </select>
                  <SlotBox
                    text="Enabled"
                    checked={slot.enabled}
                    label={label}
                    disabled={disabled}
                    title={ENABLED_TITLE}
                    onChange={(enabled) => setSlot(withSlotEnabled(slot, enabled))}
                  />
                  <SlotBox
                    text="Default"
                    checked={slot.default}
                    label={label}
                    disabled={disabled || !slot.enabled}
                    title={slot.enabled ? undefined : NO_DEFAULT_TITLE}
                    onChange={(checked) =>
                      onChange((p) => ({ ...p, subtitles: withDefaultSlot(p.subtitles, slotIndex, checked) }))
                    }
                  />
                  <ConditionsButton
                    texts={slot.conditions.map((c) => conditionText(c, slot.language))}
                    label={label}
                    open={open}
                    controls={`${key}-conditions`}
                    dimmed={!slot.enabled}
                    onToggle={() => setSlotOpen(key, !open)}
                  />
                  <span className="ml-auto">
                    <ItemActions
                      group={subtitleGroup}
                      index={slotIndex}
                      count={profile.subtitles.length}
                      label={label}
                      disabled={disabled}
                      onMove={(delta) =>
                        onChange((p) => ({ ...p, subtitles: moveItem(p.subtitles, slotIndex, delta) }))
                      }
                      onRemove={() => onChange((p) => ({ ...p, subtitles: removeAt(p.subtitles, slotIndex) }))}
                    />
                  </span>
                </div>
                {open && (
                  <SlotConditions
                    id={`${key}-conditions`}
                    label={label}
                    languages={slot.conditions.map((c) => c.language)}
                    whenMet={slot.whenMet}
                    enabled={slot.enabled}
                    disabled={disabled}
                    onWhenMet={(whenMet) => setSlot({ ...slot, whenMet })}
                    kindField={(i, what) => (
                      <select
                        aria-label={`${what}: kind`}
                        className={FIELD}
                        disabled={disabled}
                        value={slot.conditions[i].kind}
                        onChange={(event) =>
                          setConditions(
                            replaceAt(slot.conditions, i, {
                              ...slot.conditions[i],
                              kind: event.target.value as ConditionKind,
                            }),
                          )
                        }
                      >
                        {CONDITION_KINDS.map((kind) => (
                          <option key={kind.value} value={kind.value}>
                            {kind.label}
                          </option>
                        ))}
                      </select>
                    )}
                    onLanguage={(i, language) =>
                      setConditions(replaceAt(slot.conditions, i, { ...slot.conditions[i], language }))
                    }
                    onRemove={(i) => setConditions(removeAt(slot.conditions, i))}
                    onAdd={() => setConditions([...slot.conditions, newSubtitleCondition()])}
                  />
                )}
              </li>
            );
          })}
        </ol>
        <Button
          size="sm"
          variant="outline"
          className="h-7 self-start px-2 text-xs"
          disabled={disabled}
          onClick={() => onChange((p) => ({ ...p, subtitles: [...p.subtitles, newSubtitleSlot()] }))}
        >
          <Plus aria-hidden />
          Add subtitle slot
        </Button>
      </SettingRow>
    </>
  );
}

/**
 * The language profiles (D12, D22) and the rule for tracks no slot takes. Each profile folds; what
 * is folded stays so across pages and starts (by name). A link to a folded profile opens it.
 */
export function ProfilesEditor({
  rules,
  defaults,
  disabled,
  onChange,
  anchor = null,
}: {
  rules: RuleSet_Serialize;
  /** For the resets of single parts; `null` until loaded. */
  defaults: RuleSet_Serialize | null;
  disabled: boolean;
  onChange: Update<RuleSet_Serialize>;
  /** The section a link opens the page at; a folded profile it names opens. */
  anchor?: string | null;
}) {
  const collapsed = useCollapsedProfiles();
  const folded = collapsed.folded;
  const fold = (name: string, on: boolean) => {
    if (folded !== null) collapsed.set(foldedAfter(folded, rules.profiles, name, on));
  };
  const linked = rules.profiles.find((_, i) => profileAnchor(i) === anchor);
  // Runs before the settings view scrolls to the profile (a child's effect runs first).
  useEffect(() => {
    if (linked !== undefined && folded !== null && isFolded(folded, linked.name)) {
      collapsed.set(foldedAfter(folded, rules.profiles, linked.name, false));
    }
  });
  const changeProfile = (index: number): Update<Profile_Serialize> => (update) =>
    onChange((r) => ({ ...r, profiles: replaceAt(r.profiles, index, update(r.profiles[index])) }));
  const anyOpen = folded !== null && rules.profiles.some((p) => !isFolded(folded, p.name));
  // Until it is read, nothing shows, so no profile opens and then folds; unreadable, all are open.
  const shownFolded = folded ?? (collapsed.error !== null ? [] : null);
  return (
    <div className="flex flex-col gap-6">
      <SettingsSection id="all-profiles" title="All profiles">
        <SettingRow
          name="Tracks no slot takes"
          hint={UNLISTED_HINTS[rules.unlisted]}
          disabled={disabled}
          onReset={
            defaults !== null && defaults.unlisted !== rules.unlisted
              ? () => onChange((r) => ({ ...r, unlisted: defaults.unlisted }))
              : null
          }
        >
          <SegmentedControl
            value={rules.unlisted}
            options={UNLISTED_CHOICES}
            label="Tracks no slot takes"
            disabled={disabled}
            onChange={(unlisted) => onChange((r) => ({ ...r, unlisted }))}
          />
        </SettingRow>
      </SettingsSection>

      {!hasFallback(rules) && (
        <div role="status" className="flex items-start gap-2.5 rounded-lg border bg-card px-3 py-2 text-sm">
          <Info className="mt-0.5 h-4 w-4 shrink-0 text-primary" aria-hidden />
          <span>
            No profile applies to all other languages. Files whose original language no profile names, or is
            unknown, keep all their tracks.
          </span>
        </div>
      )}

      {shownFolded !== null && (
        <div className="flex flex-col gap-3">
          <div className="flex items-center gap-2">
            {collapsed.error && (
              <p role="alert" className="flex min-w-0 items-center gap-1.5 text-xs text-destructive">
                <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
                <span className="select-text">{collapsed.error}</span>
              </p>
            )}
            {folded !== null && rules.profiles.length > 0 && (
              <Button
                size="sm"
                variant="ghost"
                className="ml-auto h-7 px-2 text-xs"
                onClick={() => collapsed.set(anyOpen ? rules.profiles.map((p) => p.name.trim()).filter(Boolean) : [])}
              >
                {anyOpen ? <ChevronsDownUp aria-hidden /> : <ChevronsUpDown aria-hidden />}
                {anyOpen ? "Collapse all" : "Expand all"}
              </Button>
            )}
          </div>
          {/* Wider than inside a profile, so each profile reads as a block of its own. */}
          <div className="flex flex-col gap-6">
            {rules.profiles.map((profile, index) => (
              <ProfileEditor
                key={index}
                profile={profile}
                index={index}
                defaults={defaults}
                count={rules.profiles.length}
                disabled={disabled}
                folded={isFolded(shownFolded, profile.name)}
                onFold={(on) => fold(profile.name, on)}
                onChange={changeProfile(index)}
                onRename={(name) => {
                  // A folded profile stays folded under its new name.
                  if (folded !== null && isFolded(folded, profile.name)) {
                    collapsed.set(foldedRenamed(folded, profile.name, name));
                  }
                  changeProfile(index)((p) => ({ ...p, name }));
                }}
                onMove={(delta) => onChange((r) => ({ ...r, profiles: moveItem(r.profiles, index, delta) }))}
                onRemove={() => onChange((r) => ({ ...r, profiles: removeAt(r.profiles, index) }))}
              />
            ))}
          </div>
        </div>
      )}

      <Button
        size="sm"
        variant="outline"
        className="self-start"
        disabled={disabled}
        onClick={() => onChange((r) => ({ ...r, profiles: [...r.profiles, newProfile(r.profiles)] }))}
      >
        <Plus aria-hidden />
        Add profile
      </Button>
    </div>
  );
}
