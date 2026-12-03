import { useEffect } from "react";
import { ChevronRight, ChevronsDownUp, ChevronsUpDown, CircleAlert, Info, Plus } from "lucide-react";
import type { LanguageRef, Profile_Serialize, RuleSet_Serialize, SubtitleKind } from "@/bindings";
import { Button } from "@/components/ui/button";
import { useCollapsedProfiles } from "@/hooks/use-collapsed-profiles";
import { LINKED_FRAME } from "@/lib/linked";
import {
  SUBTITLE_KINDS,
  codeOf,
  defaultOf,
  differsFromDefault,
  foldedAfter,
  foldedRenamed,
  hasFallback,
  isFolded,
  moveItem,
  newAudioSlot,
  newProfile,
  newSubtitleSlot,
  profileSummary,
  removeAt,
  replaceAt,
  withDefaultSlot,
  withSubtitleKind,
} from "@/lib/rule-draft";
import { profileAnchor } from "@/lib/reason-source";
import { cn } from "@/lib/utils";
import { ChipList } from "./chip-list";
import { ItemActions, type Update } from "./list-controls";
import { ChangedDot, FIELD, ResetButton, SettingRow, SettingsSection, Switch } from "./settings-form";

/** The language of a slot: the file's original language or a code. */
function SlotLanguage({
  value,
  label,
  disabled,
  onChange,
}: {
  value: LanguageRef;
  label: string;
  disabled: boolean;
  onChange: (value: LanguageRef) => void;
}) {
  const code = codeOf(value);
  return (
    <span className="flex items-center gap-1.5">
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
      {code !== null && (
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

function DefaultBox({
  checked,
  label,
  disabled,
  onChange,
}: {
  checked: boolean;
  label: string;
  disabled: boolean;
  onChange: (checked: boolean) => void;
}) {
  return (
    <label className="flex shrink-0 items-center gap-1.5 text-xs">
      <input
        type="checkbox"
        className="size-4 accent-primary"
        aria-label={`${label}: default`}
        checked={checked}
        disabled={disabled}
        onChange={(event) => onChange(event.target.checked)}
      />
      Default
    </label>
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
        hint="Each slot keeps the matching audio tracks in this order. The first kept track on the Default slot becomes the default track; one slot can be the Default slot, or none."
        stacked
      >
        <ol className="flex flex-col gap-1">
          {profile.audio.map((slot, slotIndex) => {
            const label = `audio slot ${slotIndex + 1} of ${name}`;
            return (
              <li key={slotIndex} className="flex flex-wrap items-center gap-2">
                <span className="w-5 text-right text-xs tabular-nums text-muted-foreground">{slotIndex + 1}.</span>
                <SlotLanguage
                  value={slot.language}
                  label={label}
                  disabled={disabled}
                  onChange={(language) =>
                    onChange((p) => ({ ...p, audio: replaceAt(p.audio, slotIndex, { ...slot, language }) }))
                  }
                />
                <DefaultBox
                  checked={slot.default}
                  label={label}
                  disabled={disabled}
                  onChange={(checked) =>
                    onChange((p) => ({ ...p, audio: withDefaultSlot(p.audio, slotIndex, checked) }))
                  }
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
        hint="Each slot keeps the matching subtitles of its kind in this order. The first kept subtitle on the Default slot becomes the default track; one slot can be the Default slot, or none. An SDH slot set to Only without Full keeps its subtitles only when the file keeps no Full subtitle in that language."
        stacked
      >
        <ol className="flex flex-col gap-1">
          {profile.subtitles.map((slot, slotIndex) => {
            const label = `subtitle slot ${slotIndex + 1} of ${name}`;
            return (
              <li key={slotIndex} className="flex flex-wrap items-center gap-2">
                <span className="w-5 text-right text-xs tabular-nums text-muted-foreground">{slotIndex + 1}.</span>
                <SlotLanguage
                  value={slot.language}
                  label={label}
                  disabled={disabled}
                  onChange={(language) =>
                    onChange((p) => ({ ...p, subtitles: replaceAt(p.subtitles, slotIndex, { ...slot, language }) }))
                  }
                />
                <select
                  aria-label={`${label}: kind`}
                  className={FIELD}
                  disabled={disabled}
                  value={slot.kind}
                  onChange={(event) =>
                    onChange((p) => ({
                      ...p,
                      subtitles: replaceAt(p.subtitles, slotIndex, withSubtitleKind(slot, event.target.value as SubtitleKind)),
                    }))
                  }
                >
                  {SUBTITLE_KINDS.map((kind) => (
                    <option key={kind.value} value={kind.value}>
                      {kind.label}
                    </option>
                  ))}
                </select>
                <DefaultBox
                  checked={slot.default}
                  label={label}
                  disabled={disabled}
                  onChange={(checked) =>
                    onChange((p) => ({ ...p, subtitles: withDefaultSlot(p.subtitles, slotIndex, checked) }))
                  }
                />
                {slot.kind === "sdh" && (
                  <label
                    className="flex shrink-0 items-center gap-1.5 text-xs"
                    title="Keep these SDH subtitles only when the file keeps no Full subtitle in this language"
                  >
                    <input
                      type="checkbox"
                      className="size-4 accent-primary"
                      aria-label={`${label}: only without Full`}
                      checked={slot.onlyWithoutFull}
                      disabled={disabled}
                      onChange={(event) =>
                        onChange((p) => ({
                          ...p,
                          subtitles: replaceAt(p.subtitles, slotIndex, {
                            ...slot,
                            onlyWithoutFull: event.target.checked,
                          }),
                        }))
                      }
                    />
                    Only without Full
                  </label>
                )}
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
          name="Remove tracks no slot takes"
          hint="Off: audio and subtitle tracks that match no slot of the profile stay, after the tracks the slots take."
          disabled={disabled}
          onReset={
            defaults !== null && defaults.removeUnlisted !== rules.removeUnlisted
              ? () => onChange((r) => ({ ...r, removeUnlisted: defaults.removeUnlisted }))
              : null
          }
        >
          <Switch
            checked={rules.removeUnlisted}
            label="Remove tracks no slot takes"
            disabled={disabled}
            onChange={(checked) => onChange((r) => ({ ...r, removeUnlisted: checked }))}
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
