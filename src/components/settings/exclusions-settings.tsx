import { LoaderCircle } from "lucide-react";
import type { Exclusions } from "@/bindings";
import { ErrorLine } from "@/components/error-line";
import { useExclusions } from "@/hooks/use-exclusions";
import { useSidecarSetting } from "@/hooks/use-sidecar-setting";
import { ChipList } from "./chip-list";
import { SettingRow, SettingsSection, Switch } from "./settings-form";

const LISTS = [
  {
    field: "folders",
    title: "Folders",
    label: "Excluded folder names",
    placeholder: "Add a folder name, e.g. Extras",
    hint: "Folders with these names are not searched when you add a folder.",
  },
  {
    field: "files",
    title: "File names",
    label: "Excluded file names",
    placeholder: "Add a file name, e.g. *sample*",
    hint: "Video files with these names are left out when you add a folder.",
  },
] as const satisfies readonly { field: keyof Exclusions; title: string; label: string; placeholder: string; hint: string }[];

/** Subtitle files next to a video come with it (D34); saved on each change. */
function SidecarSection() {
  const sidecars = useSidecarSetting();
  return (
    <SettingsSection title="Subtitles">
      <SettingRow
        name="Add subtitles next to the video"
        hint="When a video is added to the list, subtitle files beside it that carry its name (Film.de.srt for Film.mkv) are copied into Muxo's data folder and added as tracks; later analyses take no new ones (add those by dragging them in). Language, forced and SDH come from the file name."
        disabled={sidecars.busy}
        onReset={sidecars.on === false ? () => void sidecars.set(true) : null}
      >
        {sidecars.on === null ? (
          <span className="text-xs text-muted-foreground">Reading…</span>
        ) : (
          <Switch
            checked={sidecars.on}
            label="Add subtitles next to the video"
            disabled={sidecars.busy}
            onChange={(on) => void sidecars.set(on)}
          />
        )}
      </SettingRow>
      {sidecars.error && <ErrorLine message={sidecars.error} className="py-2" />}
    </SettingsSection>
  );
}

function sameList(a: string[], b: string[]): boolean {
  return a.length === b.length && a.every((entry, i) => entry === b[i]);
}

/**
 * Settings › Exclusions (D31): the folder and file names the folder search leaves out, each list
 * saved on every change. A chosen file or folder is always added; files already listed stay.
 */
export function ExclusionsSettings() {
  const exclusions = useExclusions();
  const { saved, defaults, busy } = exclusions;

  if (saved === null) {
    return exclusions.error ? (
      <ErrorLine message={exclusions.error} size="sm" />
    ) : (
      <p className="flex items-center gap-2 text-sm text-muted-foreground">
        <LoaderCircle className="h-4 w-4 animate-spin text-primary" aria-hidden />
        Loading the exclusions…
      </p>
    );
  }

  return (
    <div className="flex flex-col gap-6">
      <SidecarSection />
      <p className="text-sm text-muted-foreground">
        An entry is compared with the whole name, without case. <code className="font-mono">*</code> stands for any
        characters, <code className="font-mono">?</code> for one: “*sample*” leaves out “Movie.Sample.mkv”, while
        “Extras” leaves out only a folder named exactly so. What you choose or drop yourself is always added, and files
        already in the list stay.
      </p>
      {exclusions.error && <ErrorLine message={exclusions.error} />}
      {LISTS.map((list) => (
        <SettingsSection
          key={list.field}
          title={list.title}
          disabled={busy}
          onReset={
            defaults !== null && !sameList(saved[list.field], defaults[list.field])
              ? () => void exclusions.save({ ...saved, [list.field]: defaults[list.field] })
              : null
          }
        >
          <div className="flex flex-col gap-2 py-3">
            <span className="text-xs text-muted-foreground">{list.hint}</span>
            <ChipList
              values={saved[list.field]}
              label={list.label}
              placeholder={list.placeholder}
              emptyText="Nothing is left out."
              disabled={busy}
              onChange={(values) => void exclusions.save({ ...saved, [list.field]: values })}
            />
          </div>
        </SettingsSection>
      ))}
    </div>
  );
}
