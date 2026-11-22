import { commands, type LogLevel } from "@/bindings";
import { useBackendValue } from "./use-backend-value";

/** The log file (D33): its level, where it is, and opening its folder. */
export function useLogSettings() {
  const log = useBackendValue(commands.logSettings, "The log settings");
  return {
    settings: log.value,
    error: log.error,
    busy: log.busy,
    setLevel: (level: LogLevel) =>
      log.update(
        () => commands.setLogLevel(level),
        (kept, current) => (current === null ? current : { ...current, level: kept }),
        "The log level could not be saved",
      ),
    openFolder: () => log.act(commands.openLogFolder, "The log folder could not be opened"),
  };
}
