import { useLayoutEffect, useRef } from "react";
import { CircleAlert, FolderOpen, LoaderCircle, RefreshCw, TriangleAlert } from "lucide-react";
import { commands, RECENT_LOG_LINES, type LogLevel } from "@/bindings";
import { CopyButton } from "@/components/copy-button";
import { Button } from "@/components/ui/button";
import { useBackendValue } from "@/hooks/use-backend-value";
import { useLogSettings } from "@/hooks/use-log-settings";
import { cn } from "@/lib/utils";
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
          onReset={current.level === "info" ? null : () => void log.setLevel("info")}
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
      {current.folder !== null && <RecentLog />}
    </div>
  );
}

/**
 * The newest lines of the log (D95), read by the backend from the end of muxo.log (and
 * muxo.log.1). Read again only on "Refresh", so the lines stand still while being read; the
 * newest is at the bottom and in view. Warnings and errors are tinted, their level is in the text
 * too.
 */
function RecentLog() {
  const recent = useBackendValue(commands.recentLog, "The log");
  const box = useRef<HTMLDivElement>(null);
  const lines = recent.value?.lines ?? null;
  useLayoutEffect(() => {
    const element = box.current;
    if (element && lines !== null) element.scrollTop = element.scrollHeight;
  }, [lines]);
  const refresh = () => void recent.update(() => commands.recentLog(), (data) => data, "The log could not be read");
  const text = (lines ?? []).map((line) => line.text).join("\n");

  return (
    <SettingsSection
      title="Recent log lines"
      actions={
        <>
          <Button size="sm" variant="ghost" className="h-7 px-2 text-xs" disabled={recent.busy} onClick={refresh}>
            <RefreshCw aria-hidden />
            Refresh
          </Button>
          {text !== "" && <CopyButton text={text} />}
        </>
      }
    >
      <div className="flex flex-col gap-2 py-3">
        <p className="text-xs text-muted-foreground">
          The newest lines of muxo.log, at most {RECENT_LOG_LINES.toLocaleString("en")}, newest at the bottom; “Refresh” reads
          them again. They name files and folders, and so does what you copy.
        </p>
        {recent.value?.crashLog && (
          <p className="flex items-center gap-1.5 text-xs text-warning">
            <TriangleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
            There is a crash.log from an earlier crash; “Open log folder” shows it.
          </p>
        )}
        {recent.error && (
          <p role="alert" className="flex items-center gap-1.5 text-xs text-destructive">
            <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
            <span className="select-text">{recent.error}</span>
          </p>
        )}
        <div
          ref={box}
          role="log"
          aria-label="Recent log lines"
          // Scrolls with the keyboard too.
          tabIndex={0}
          className="h-96 overflow-y-auto rounded-md border bg-background p-2 font-mono text-2xs leading-4 whitespace-pre-wrap break-words select-text focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring [scrollbar-gutter:stable]"
        >
          {lines === null ? (
            <span className="text-muted-foreground">{recent.error ? "" : "Reading…"}</span>
          ) : lines.length === 0 ? (
            <span className="text-muted-foreground">No log lines yet.</span>
          ) : (
            lines.map((line, i) => (
              <div
                // The same line can repeat; its place is its identity here.
                key={i}
                className={cn(line.level === "error" && "text-destructive", line.level === "warn" && "text-warning")}
              >
                {line.text}
              </div>
            ))
          )}
        </div>
      </div>
    </SettingsSection>
  );
}
