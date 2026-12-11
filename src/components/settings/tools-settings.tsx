import { CircleAlert, FolderOpen, LoaderCircle, Search, Wrench } from "lucide-react";
import type { ReactNode } from "react";
import { commands, type MpvPlacement, type PackageStatus_Serialize } from "@/bindings";
import { Button } from "@/components/ui/button";
import { OptionalToolCard, PackageState, ProgramTable } from "@/components/tools-panel";
import { useBackendValue } from "@/hooks/use-backend-value";
import { PLAYBACK_SPEEDS, usePlaybackSpeed } from "@/hooks/use-playback-speed";
import type { useTools } from "@/hooks/use-tools";
import { SegmentedControl, SettingRow, SettingsSection, Switch } from "./settings-form";

type Tools = ReturnType<typeof useTools>;

/**
 * Settings › Tools (D30): per package the folder Muxo takes its programs from, or the automatic
 * search, with the state of each program. Each change is saved and checked at once.
 */
export function ToolsSettings({ tools, onOpenTools }: { tools: Tools; onOpenTools: () => void }) {
  // Status, install and update live in the Tools view; this page keeps where the tools come from
  // (G20, D207). The link is there before the check too.
  const toView = (
    <Button size="sm" variant="outline" className="self-start" onClick={onOpenTools}>
      <Wrench aria-hidden />
      Status, install and update in the Tools view
    </Button>
  );
  if (tools.status === null) {
    return (
      <div className="flex flex-col gap-6">
        {toView}
        {tools.error ? (
          <p role="alert" className="flex items-center gap-1.5 text-sm text-destructive">
            <CircleAlert className="h-4 w-4 shrink-0" aria-hidden />
            {tools.error}
          </p>
        ) : (
          <p className="flex items-center gap-2 text-sm text-muted-foreground">
            <LoaderCircle className="h-4 w-4 animate-spin text-primary" aria-hidden />
            Checking the tools…
          </p>
        )}
      </div>
    );
  }
  return (
    <div className="flex flex-col gap-6">
      {toView}
      {tools.status.packages.map((pkg) => (
        // mpv is a package since D115; its own settings follow its folder and status.
        <PackageSettings key={pkg.package} pkg={pkg} tools={tools}>
          {pkg.package === "mpv" && <MpvSettings />}
        </PackageSettings>
      ))}
      <SettingsSection title={`${tools.status.sevenZip.displayName} (optional)`}>
        <SettingRow name="Status" stacked>
          <OptionalToolCard tool={tools.status.sevenZip} />
        </SettingRow>
      </SettingsSection>
    </div>
  );
}

function PackageSettings({ pkg, tools, children }: { pkg: PackageStatus_Serialize; tools: Tools; children?: ReactNode }) {
  const saving = tools.savingFolder === pkg.package;
  const error = tools.folderError?.package === pkg.package ? tools.folderError.message : null;
  return (
    <SettingsSection title={pkg.displayName}>
      <SettingRow
        name="Folder"
        hint={`Muxo takes the ${pkg.displayName} programs only from this folder. Without one, it looks in the tools folder next to Muxo, then on the PATH.`}
        stacked
      >
        <div className="flex flex-wrap items-center gap-2">
          <span className="min-w-0 max-w-full truncate text-sm" title={pkg.folder ?? undefined}>
            {pkg.folder ?? <span className="italic text-muted-foreground">Automatic search</span>}
          </span>
          <Button
            size="sm"
            variant="outline"
            disabled={saving}
            onClick={() => void tools.chooseFolder(pkg.package, pkg.displayName)}
          >
            <FolderOpen aria-hidden />
            {saving ? "Checking…" : "Choose folder…"}
          </Button>
          {pkg.folder !== null && (
            <Button size="sm" variant="ghost" disabled={saving} onClick={() => void tools.searchAutomatically(pkg.package)}>
              <Search aria-hidden />
              Use automatic search
            </Button>
          )}
        </div>
        {error && (
          <p role="alert" className="flex items-start gap-1.5 text-xs text-destructive">
            <CircleAlert className="mt-0.5 h-3.5 w-3.5 shrink-0" aria-hidden />
            <span className="select-text">{error}</span>
          </p>
        )}
      </SettingRow>
      <SettingRow name="Status" hint={pkg.hint ?? undefined} stacked>
        <PackageState pkg={pkg} />
        <ProgramTable pkg={pkg} />
      </SettingRow>
      {children}
    </SettingsSection>
  );
}

/** mpv (D64): the speed "Play with this subtitle" starts it at, and where its window goes. */
function MpvSettings() {
  const playback = usePlaybackSpeed();
  const current = playback.speed === null ? null : String(playback.speed);
  return (
    <>
      <SettingRow
        name="Playback speed"
        hint="The speed mpv starts at when you play a file with a subtitle track."
        disabled={playback.busy}
        onReset={playback.speed !== null && playback.speed !== 1 ? () => void playback.set(1) : null}
      >
        {current === null ? (
          <span className="text-xs text-muted-foreground">Reading…</span>
        ) : (
          <SegmentedControl
            label="Playback speed"
            value={PLAYBACK_SPEEDS.find((speed) => speed === current) ?? "1"}
            options={PLAYBACK_SPEEDS.map((speed) => ({ value: speed, label: `${speed}×` }))}
            disabled={playback.busy}
            onChange={(speed) => void playback.set(Number(speed))}
          />
        )}
      </SettingRow>
      <MpvPlacementRow />
      <MpvOnTopRow />
      <MpvInEditorRow />
      {playback.error && (
        <p role="alert" className="flex items-center gap-1.5 py-2 text-xs text-destructive">
          <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
          {playback.error}
        </p>
      )}
    </>
  );
}

const PLACEMENTS: { value: MpvPlacement; label: string }[] = [
  { value: "rightOfMuxo", label: "Right of Muxo" },
  { value: "leftOfMuxo", label: "Left of Muxo" },
  { value: "system", label: "Where the system puts it" },
];

/**
 * Where an mpv Muxo starts opens (D106): mpv does not tell where its window was moved to, so it
 * opens at a fixed place beside Muxo; an open mpv stays where it was moved.
 */
function MpvPlacementRow() {
  const placement = useBackendValue(commands.mpvPlacement, "Where mpv opens");
  const value = placement.value;
  return (
    <SettingRow
      name="Where mpv opens"
      hint={
        <>
          A new mpv window opens beside Muxo, on the other side if there is no room, else where the system
          puts it. An open mpv stays where you moved it. On Linux with Wayland the system always decides.
          {placement.error && (
            <span role="alert" className="mt-1 flex items-center gap-1.5 text-destructive">
              <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
              {placement.error}
            </span>
          )}
        </>
      }
      disabled={placement.busy}
      onReset={value !== null && value !== "rightOfMuxo" ? () => void placement.save(() => commands.setMpvPlacement("rightOfMuxo")) : null}
    >
      {value === null ? (
        <span className="text-xs text-muted-foreground">Reading…</span>
      ) : (
        <SegmentedControl
          label="Where mpv opens"
          value={value}
          options={PLACEMENTS}
          disabled={placement.busy}
          onChange={(next) => void placement.save(() => commands.setMpvPlacement(next))}
        />
      )}
    </SettingRow>
  );
}

/**
 * Whether mpv shows inside Muxo (D109, D146): in a child window of Muxo's, at the top
 * of the Timing tab of a subtitle and of Audio sync. Windows only; under Linux the switch is shown
 * locked, with the reason.
 */
function MpvInEditorRow() {
  const setting = useBackendValue(commands.mpvInEditor, "Show mpv inside Muxo");
  const value = setting.value;
  const supported = value?.supported !== false;
  return (
    <SettingRow
      name="Show mpv inside Muxo"
      hint={
        <>
          {supported
            ? "The film shows in Edit Subtitles (Timing tab), moving with Muxo, instead of a window of its own. Switched off, mpv opens as its own window again."
            : "Windows only: on Linux mpv always opens as a window of its own."}
          {setting.error && (
            <span role="alert" className="mt-1 flex items-center gap-1.5 text-destructive">
              <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
              {setting.error}
            </span>
          )}
        </>
      }
      disabled={setting.busy || !supported}
      onReset={value !== null && supported && !value.on ? () => void setting.save(() => commands.setMpvInEditor(true)) : null}
    >
      {value === null ? (
        <span className="text-xs text-muted-foreground">Reading…</span>
      ) : (
        <Switch
          checked={value.on && value.supported}
          label="Show mpv inside Muxo"
          disabled={setting.busy || !value.supported}
          onChange={(on) => void setting.save(() => commands.setMpvInEditor(on))}
        />
      )}
    </SettingRow>
  );
}

/**
 * Whether an mpv Muxo starts stays above other windows (D107); the mpv Muxo controls switches at
 * once, the next one starts so.
 */
function MpvOnTopRow() {
  const onTop = useBackendValue(commands.mpvOnTop, "Keep mpv on top");
  const value = onTop.value;
  return (
    <SettingRow
      name="Keep mpv on top"
      hint={
        <>
          mpv stays above other windows, also when you click in Muxo; key T in mpv switches it for that window. Not
          under Wayland: there the system decides.
          {onTop.error && (
            <span role="alert" className="mt-1 flex items-center gap-1.5 text-destructive">
              <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
              {onTop.error}
            </span>
          )}
        </>
      }
      disabled={onTop.busy}
      onReset={value === false ? () => void onTop.save(() => commands.setMpvOnTop(true)) : null}
    >
      {value === null ? (
        <span className="text-xs text-muted-foreground">Reading…</span>
      ) : (
        <Switch
          checked={value}
          label="Keep mpv on top"
          disabled={onTop.busy}
          onChange={(on) => void onTop.save(() => commands.setMpvOnTop(on))}
        />
      )}
    </SettingRow>
  );
}
