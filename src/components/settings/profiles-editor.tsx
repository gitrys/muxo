import { useState, type FormEvent } from "react";
import { ArrowDown, ArrowUp, Info, Plus, Trash2, X } from "lucide-react";
import type { LanguageRef, Profile_Serialize, RuleSet_Serialize, SubtitleKind } from "@/bindings";
import { Button } from "@/components/ui/button";
import {
  SUBTITLE_KINDS,
  addCode,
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
import { ChangedDot, FIELD, ResetButton, SettingRow, SettingsSection, Switch } from "./settings-form";

type Update<T> = (update: (value: T) => T) => void;

/** Focuses a move button after its item moved, so arrow presses can follow the item. */
function focusMoved(group: string, index: number, delta: -1 | 1) {
  requestAnimationFrame(() => {
    const same = document.querySelector<HTMLButtonElement>(`[data-move="${group}-${index}-${delta}"]`);
    const other = document.querySelector<HTMLButtonElement>(`[data-move="${group}-${index}-${-delta}"]`);
    (same && !same.disabled ? same : other)?.focus();
  });
}

/** Up, down and remove for one item of an ordered list. */
function ItemActions({
  group,
  index,
  count,
  label,
  disabled,
  onMove,
  onRemove,
}: {
  group: string;
  index: number;
  count: number;
  /** Names the item for screen readers, e.g. "audio slot 2". */
  label: string;
  disabled: boolean;
  onMove: (delta: -1 | 1) => void;
  onRemove: () => void;
}) {
  const move = (delta: -1 | 1) => {
    onMove(delta);
    focusMoved(group, index + delta, delta);
  };
  return (
    <span className="flex shrink-0 items-center">
      <Button
        size="icon"
        variant="ghost"
        className="size-7"
        data-move={`${group}-${index}--1`}
        aria-label={`Move ${label} up`}
        title="Move up"
        disabled={disabled || index === 0}
        onClick={() => move(-1)}
      >
        <ArrowUp aria-hidden />
      </Button>
      <Button
        size="icon"
        variant="ghost"
        className="size-7"
        data-move={`${group}-${index}-1`}
        aria-label={`Move ${label} down`}
        title="Move down"
        disabled={disabled || index === count - 1}
        onClick={() => move(1)}
      >
        <ArrowDown aria-hidden />
      </Button>
      <Button
        size="icon"
        variant="ghost"
        className="size-7"
        aria-label={`Remove ${label}`}
        title="Remove"
        disabled={disabled}
        onClick={onRemove}
      >
        <Trash2 aria-hidden />
      </Button>
    </span>
  );
}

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

/** Original languages of a profile as removable chips, with a field to add one. */
function OriginalLanguages({
  codes,
  profileName,
  disabled,
  onChange,
}: {
  codes: string[];
  profileName: string;
  disabled: boolean;
  onChange: (codes: string[]) => void;
}) {
  const [typed, setTyped] = useState("");
  const add = (event: FormEvent) => {
    event.preventDefault();
    onChange(addCode(codes, typed));
    setTyped("");
  };
  return (
    <div className="flex flex-wrap items-center gap-1.5">
      {codes.length === 0 && <span className="text-xs text-muted-foreground">All other languages</span>}
      {codes.map((code, index) => (
        <span key={code} className="inline-flex h-7 items-center gap-1 rounded-md border bg-background pl-2 pr-0.5 text-xs">
          {code}
          <Button
            size="icon"
            variant="ghost"
            className="size-6"
            aria-label={`Remove ${code} from ${profileName}`}
            disabled={disabled}
            onClick={() => onChange(removeAt(codes, index))}
          >
            <X aria-hidden />
          </Button>
        </span>
      ))}
      <form onSubmit={add} className="flex items-center gap-1">
        <input
          type="text"
          aria-label={`Add an original language to ${profileName}`}
          placeholder="Add, e.g. ja"
          className={`${FIELD} w-28`}
          disabled={disabled}
          value={typed}
          onChange={(event) => setTyped(event.target.value)}
        />
        <Button type="submit" size="sm" variant="outline" className="h-7 px-2 text-xs" disabled={disabled || typed.trim() === ""}>
          Add
        </Button>
      </form>
    </div>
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
          {changed && <ChangedDot />}
        </span>
      }
      actions={
        <span className="flex items-center gap-1">
          {changed && original && (
            <ResetButton name={`profile ${name}`} disabled={disabled} onReset={() => onChange(() => original)} />
          )}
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
        <OriginalLanguages
          codes={profile.originalLanguages}
          profileName={name}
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
      <SettingsSection title="All profiles">
        <SettingRow
          name="Remove tracks no slot takes"
          hint="Off: audio and subtitle tracks that match no slot of the profile stay, after the tracks the slots take."
          disabled={disabled}
          onReset={
            defaults !== null && defaults.removeUnlisted !== rules.removeUnlisted
              ? () => onChange((r) => ({ ...r, removeUnlisted: defaults.removeUnlisted }))
              : undefined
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
