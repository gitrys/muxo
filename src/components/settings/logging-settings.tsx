import { CircleAlert, FolderOpen, LoaderCircle } from "lucide-react";
import type { LogLevel } from "@/bindings";
import { CopyButton } from "@/components/copy-button";
import { Button } from "@/components/ui/button";
import { useLogSettings } from "@/hooks/use-log-settings";
import { SegmentedControl, SettingRow, SettingsSection } from "./settings-form";

const LEVELS: { value: LogLevel; label: string }[] = [
  { value: "error", label: "Error" },
  { value: "warn", label: "Warn" },
  { value: "info", label: "Info" },
  { value: "debug", label: "Debug" },
];

/** Settings › Logging (Inventar 11.10, D33): level of the log file and its folder. */
export function LoggingSettings() {
  const log = useLogSettings();
  const current = log.settings;
  if (current === null) {
    return log.error ? (
      <p role="alert" className="flex items-center gap-1.5 text-sm text-destructive">
        <CircleAlert className="h-4 w-4 shrink-0" aria-hidden />
        {log.error}
      </p>
    ) : (
      <p className="flex items-center gap-2 text-sm text-muted-foreground">
        <LoaderCircle className="h-4 w-4 animate-spin text-primary" aria-hidden />
        Loading…
      </p>
    );
  }
  return (
    <div className="flex flex-col gap-6">
      {log.error && (
        <p role="alert" className="flex items-center gap-1.5 text-xs text-destructive">
          <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
          <span className="min-w-0 flex-1 select-text">{log.error}</span>
          <CopyButton text={log.error} />
        </p>
      )}
      <SettingsSection title="Log file">
        <SettingRow
          name="Level"
          hint="Info notes jobs and problems; Debug also each program run and TMDB request (never the key). Messages of the libraries Muxo uses go in from Warn on."
          disabled={log.busy}
          onReset={current.level === "info" ? undefined : () => void log.setLevel("info")}
        >
          <SegmentedControl
            value={current.level}
            options={LEVELS}
            label="Log level"
            disabled={log.busy}
            onChange={(level) => void log.setLevel(level)}
          />
        </SettingRow>
        <SettingRow
          name="Folder"
          hint="muxo.log, the older muxo.log.1 (from 5 MB on), and crash.log after a crash."
          stacked
        >
          <div className="flex flex-wrap items-center gap-2">
            <span className="min-w-0 max-w-full truncate select-text text-sm" title={current.folder ?? undefined}>
              {current.folder ?? <span className="italic text-muted-foreground">No data folder</span>}
            </span>
            <Button size="sm" variant="outline" disabled={current.folder === null} onClick={() => void log.openFolder()}>
              <FolderOpen aria-hidden />
              Open log folder
            </Button>
          </div>
        </SettingRow>
      </SettingsSection>
    </div>
  );
}
