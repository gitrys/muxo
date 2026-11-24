import { Info, Plus } from "lucide-react";
import type { LanguageRef, Profile_Serialize, RuleSet_Serialize, SubtitleKind } from "@/bindings";
import { Button } from "@/components/ui/button";
import {
  SUBTITLE_KINDS,
  codeOf,
  defaultOf,
  differsFromDefault,
  hasFallback,
  moveItem,
  newAudioSlot,
  newProfile,
  newSubtitleSlot,
  removeAt,
  replaceAt,
} from "@/lib/rule-draft";
import { profileAnchor } from "@/lib/reason-source";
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

function ProfileEditor({
  profile,
  index,
  count,
  disabled,
  onChange,
  onMove,
  defaults,
  onRemove,
}: {
  profile: Profile_Serialize;
  index: number;
  count: number;
  disabled: boolean;
  defaults: RuleSet_Serialize | null;
  onChange: Update<Profile_Serialize>;
  onMove: (delta: -1 | 1) => void;
  onRemove: () => void;
}) {
  const name = profile.name.trim() === "" ? `Profile ${index + 1}` : profile.name;
  const audioGroup = `audio-${index}`;
  const subtitleGroup = `subtitles-${index}`;
  const original = defaultOf(profile, defaults);
  const changed = differsFromDefault(profile, defaults);
  return (
    <SettingsSection
      // A reason in the track table links here (D54).
      id={profileAnchor(index)}
      title={
        <span className="flex items-center gap-2 normal-case tracking-normal">
          <span className="tabular-nums">{index + 1}.</span>
          <input
            type="text"
            aria-label={`Name of profile ${index + 1}`}
            className={`${FIELD} w-64 text-sm font-semibold text-foreground`}
            disabled={disabled}
            value={profile.name}
            onChange={(event) => onChange((p) => ({ ...p, name: event.target.value }))}
          />
          {profile.originalLanguages.length === 0 && (
            <span className="rounded-pill bg-muted px-1.5 text-2xs font-medium">Fallback</span>
          )}
          <ChangedDot hidden={!changed} />
        </span>
      }
      actions={
        <span className="flex items-center gap-1">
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
      }
    >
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
        hint="Each slot keeps the matching audio tracks in this order. The first kept track on a Default slot becomes the default track."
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
                    onChange((p) => ({ ...p, audio: replaceAt(p.audio, slotIndex, { ...slot, default: checked }) }))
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
        hint="Each slot keeps the matching subtitles of its kind in this order. The first kept subtitle on a Default slot becomes the default track."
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
                      subtitles: replaceAt(p.subtitles, slotIndex, { ...slot, kind: event.target.value as SubtitleKind }),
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
                    onChange((p) => ({
                      ...p,
                      subtitles: replaceAt(p.subtitles, slotIndex, { ...slot, default: checked }),
                    }))
                  }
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
    </SettingsSection>
  );
}

/** The language profiles (D12, D22) and the rule for tracks no slot takes. */
export function ProfilesEditor({
  rules,
  defaults,
  disabled,
  onChange,
}: {
  rules: RuleSet_Serialize;
  /** For the resets of single parts; `null` until loaded. */
  defaults: RuleSet_Serialize | null;
  disabled: boolean;
  onChange: Update<RuleSet_Serialize>;
}) {
  const changeProfile = (index: number): Update<Profile_Serialize> => (update) =>
    onChange((r) => ({ ...r, profiles: replaceAt(r.profiles, index, update(r.profiles[index])) }));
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

      {rules.profiles.map((profile, index) => (
        <ProfileEditor
          key={index}
          profile={profile}
          index={index}
          defaults={defaults}
          count={rules.profiles.length}
          disabled={disabled}
          onChange={changeProfile(index)}
          onMove={(delta) => onChange((r) => ({ ...r, profiles: moveItem(r.profiles, index, delta) }))}
          onRemove={() => onChange((r) => ({ ...r, profiles: removeAt(r.profiles, index) }))}
        />
      ))}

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
