import { CircleAlert } from "lucide-react";
import type { KeyState, OnlineSource } from "@/bindings";
import { useJimakuKey } from "@/hooks/use-jimaku-key";
import { useOnlineSubtitlesSetting } from "@/hooks/use-online-subtitles-setting";
import { useOpenSubtitlesKey } from "@/hooks/use-opensubtitles-key";
import { useSubdlKey } from "@/hooks/use-subdl-key";
import { useSubSourceKey } from "@/hooks/use-subsource-key";
import { ONLINE_SOURCES, sourceName } from "@/lib/subdl";
import { SettingRow, SettingsSection, Switch } from "./settings-form";

/**
 * The Online subtitles tab's list from several services (D190, D196): whether it offers "All",
 * and which services "All" searches. With none ticked by the user, every service with a key.
 */
export function OnlineSubtitlesSettings() {
  const setting = useOnlineSubtitlesSetting();
  const keys: Record<OnlineSource, KeyState | null> = {
    subdl: useSubdlKey().status?.state ?? null,
    openSubtitles: useOpenSubtitlesKey().status?.state ?? null,
    subSource: useSubSourceKey().status?.state ?? null,
    jimaku: useJimakuKey().status?.state ?? null,
  };
  const value = setting.value;
  const combined = value?.combined ?? null;
  const chosen = value?.allSources ?? [];
  /** Ticked: the services chosen, or by default every one (those without a key are skipped). */
  const ticked = (source: OnlineSource) => chosen.length === 0 || chosen.includes(source);
  const tick = (source: OnlineSource, on: boolean) => {
    const before = chosen.length === 0 ? [...ONLINE_SOURCES] : chosen;
    const next = ONLINE_SOURCES.filter((s) => (s === source ? on : before.includes(s)));
    // At least one stays; all of them is the default again.
    if (next.length === 0) return;
    void setting.change({ allSources: next.length === ONLINE_SOURCES.length ? [] : next });
  };

  return (
    <div className="flex flex-col gap-6">
      <SettingsSection title="Several services in one list">
        <SettingRow
          name="All services in one list"
          hint="The Online subtitles tab also offers “All”: it searches the services below at once and shows one list, each result with its service. Such a search counts on the quota of each."
          disabled={setting.busy}
          onReset={combined === true ? () => void setting.change({ combined: false, both: false }) : null}
        >
          {combined === null ? (
            <span className="text-xs text-muted-foreground">Reading…</span>
          ) : (
            <Switch
              checked={combined}
              label="All services in one list"
              disabled={setting.busy}
              // Off takes "All" away from the tab too, so it shows the service chosen before.
              onChange={(on) => void setting.change(on ? { combined: true } : { combined: false, both: false })}
            />
          )}
        </SettingRow>
        <SettingRow
          name="“All” searches"
          hint="By default every service with a key. Jimaku has Japanese anime subtitles only: “All” asks it only when Japanese is among the languages."
          stacked
          disabled={setting.busy || combined !== true}
          onReset={chosen.length > 0 ? () => void setting.change({ allSources: [] }) : null}
        >
          <div role="group" aria-label="Services “All” searches" className="flex flex-wrap gap-x-5 gap-y-2">
            {ONLINE_SOURCES.map((source) => {
              const checked = ticked(source);
              const last = checked && ONLINE_SOURCES.filter(ticked).length === 1;
              return (
                <label key={source} className="flex items-center gap-1.5 text-sm">
                  <input
                    type="checkbox"
                    className="size-4 accent-primary"
                    checked={checked}
                    disabled={value === null || setting.busy || combined !== true || last}
                    title={last ? "“All” needs at least one service" : undefined}
                    onChange={(event) => tick(source, event.target.checked)}
                  />
                  {sourceName(source)}
                  {keys[source] === "none" && <span className="text-xs text-muted-foreground">(no key)</span>}
                </label>
              );
            })}
          </div>
        </SettingRow>
        {setting.error && (
          <p role="alert" className="flex items-center gap-1.5 py-2 text-xs text-destructive">
            <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
            {setting.error}
          </p>
        )}
      </SettingsSection>
    </div>
  );
}
