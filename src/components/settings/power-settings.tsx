import { useEffect } from "react";
import { CircleAlert, LoaderCircle, TriangleAlert } from "lucide-react";
import { commands, type Server } from "@/bindings";
import { useBackendValue } from "@/hooks/use-backend-value";
import { usePower } from "@/hooks/use-power";
import { cn } from "@/lib/utils";
import { AFTER_JOBS_CHOICES, SERVER_SLEEP_HINT, afterJobsLabel, offerNote, offerOf, serverNote } from "@/lib/power";

/** The value of "Keep on" among the servers (D162). */
const KEEP_SERVER_ON = "keep";
import { SegmentedControl, SettingRow, SettingsSection, Switch } from "./settings-form";

/**
 * Settings › Power (D133, D134): what the PC does while jobs run and once they are done, and which
 * server goes to sleep before (D162).
 */
export function PowerSettings() {
  const power = usePower();
  const servers = useBackendValue(commands.servers, "The servers");
  const state = power.state;
  const { refreshOffers } = power;
  // Asked again each time the page opens: hibernation can be turned off while Muxo runs.
  useEffect(() => refreshOffers(), [refreshOffers]);
  if (state === null) {
    return power.error ? (
      <ErrorLine message={power.error} />
    ) : (
      <p className="flex items-center gap-2 text-sm text-muted-foreground">
        <LoaderCircle className="h-4 w-4 animate-spin text-primary" aria-hidden />
        Loading…
      </p>
    );
  }
  return (
    <div className="flex flex-col gap-6">
      {power.error && <ErrorLine message={power.error} />}
      <SettingsSection title="While jobs run">
        <SettingRow
          name="Keep the PC awake"
          hint={
            <>
              While jobs wait or run (remux, Quick-Edit, analysis, …), the PC does not go to sleep by itself. The screen
              may still turn off.
              {state.held && <span className="mt-1 block text-foreground">Kept awake now.</span>}
              {state.error && (
                <span role="alert" className="mt-1 flex items-start gap-1.5 text-destructive">
                  <CircleAlert className="mt-0.5 h-3.5 w-3.5 shrink-0" aria-hidden />
                  <span className="select-text">{state.error}</span>
                </span>
              )}
            </>
          }
          disabled={power.busy}
          onReset={state.keepAwake ? null : () => void power.setKeepAwake(true)}
        >
          <Switch
            checked={state.keepAwake}
            label="Keep the PC awake while jobs run"
            disabled={power.busy}
            onChange={(on) => void power.setKeepAwake(on)}
          />
        </SettingRow>
      </SettingsSection>
      <SettingsSection title="When all jobs are done">
        <FinishAttentionRow />
        <SettingRow
          name="Then"
          hint={
            <>
              After a remux, Quick-Edit or added audio track, once no job waits or runs any more (an analysis beside
              it is waited for). Muxo counts down 60 seconds first, so you can still cancel; a new job stops the
              countdown. Failed jobs stay in the list for the next start. The choice stays until you change it.
              {AFTER_JOBS_CHOICES.map((choice) => {
                const note = offerNote(offerOf(power.offers, choice.value));
                return (
                  note && (
                    <span
                      key={choice.value}
                      className={cn("mt-1 flex items-start gap-1.5", choice.value === state.afterJobs && "text-warning")}
                    >
                      <TriangleAlert className="mt-0.5 h-3.5 w-3.5 shrink-0 text-warning" aria-hidden />
                      <span className="select-text">
                        {afterJobsLabel(choice.value)}
                        {note.blocked ? " is not available" : " may fail"}: {note.text}
                      </span>
                    </span>
                  )
                );
              })}
              {state.afterError && (
                <span role="alert" className="mt-1 flex items-start gap-1.5 text-destructive">
                  <CircleAlert className="mt-0.5 h-3.5 w-3.5 shrink-0" aria-hidden />
                  <span className="select-text">Last time: {state.afterError}</span>
                </span>
              )}
            </>
          }
          disabled={power.busy}
          onReset={state.afterJobs === "nothing" ? null : () => void power.setAfterJobs("nothing")}
        >
          <SegmentedControl
            value={state.afterJobs}
            options={AFTER_JOBS_CHOICES.map((choice) => {
              const note = offerNote(offerOf(power.offers, choice.value));
              return { ...choice, disabled: note?.blocked === true, title: note?.text };
            })}
            label="When all jobs are done"
            disabled={power.busy}
            onChange={(action) => void power.setAfterJobs(action)}
          />
        </SettingRow>
        <ServerRow
          servers={servers.value}
          error={servers.error}
          chosen={state.afterJobsServer}
          busy={power.busy}
          onChange={(id) => void power.setAfterJobsServer(id)}
        />
      </SettingsSection>
    </div>
  );
}

/** The server put to sleep after the jobs, before the action above (D162). */
function ServerRow({
  servers,
  error,
  chosen,
  busy,
  onChange,
}: {
  servers: Server[] | null;
  error: string | null;
  chosen: number | null;
  busy: boolean;
  onChange: (id: number | null) => void;
}) {
  // The chosen server stays listed even when it cannot sleep, so its warning has a place.
  const sleepable = (servers ?? []).filter((s) => s.sshReady || s.id === chosen);
  const note = serverNote(servers, chosen);
  return (
    <SettingRow
      name="Server, before that"
      hint={
        <>
          Puts a server to sleep by SSH first, then the PC does the action above.{" "}
          <span className="text-foreground">{SERVER_SLEEP_HINT}</span> Muxo cannot tell whether someone else uses it.
          {sleepable.length === 0 && servers !== null && (
            <span className="mt-1 block">Set up suspend for a server in Settings › Servers first.</span>
          )}
          {note && (
            <span className="mt-1 flex items-start gap-1.5 text-warning">
              <TriangleAlert className="mt-0.5 h-3.5 w-3.5 shrink-0" aria-hidden />
              <span className="select-text">{note}</span>
            </span>
          )}
          {error && (
            <span role="alert" className="mt-1 flex items-start gap-1.5 text-destructive">
              <CircleAlert className="mt-0.5 h-3.5 w-3.5 shrink-0" aria-hidden />
              <span className="select-text">{error}</span>
            </span>
          )}
        </>
      }
      disabled={busy}
      onReset={chosen === null ? null : () => onChange(null)}
    >
      <SegmentedControl
        value={chosen === null ? KEEP_SERVER_ON : String(chosen)}
        options={[
          { value: KEEP_SERVER_ON, label: "Keep on" },
          ...sleepable.map((s) => ({ value: String(s.id), label: `Sleep ${s.name}` })),
        ]}
        label="Server put to sleep when all jobs are done"
        disabled={busy}
        onChange={(next) => onChange(next === KEEP_SERVER_ON ? null : Number(next))}
      />
    </SettingRow>
  );
}

function ErrorLine({ message }: { message: string }) {
  return (
    <p role="alert" className="flex items-center gap-1.5 text-sm text-destructive">
      <CircleAlert className="h-4 w-4 shrink-0" aria-hidden />
      <span className="min-w-0 flex-1 select-text">{message}</span>
    </p>
  );
}

/** A notification and the taskbar button when the jobs end in the background (W10, D210, D213). */
function FinishAttentionRow() {
  const setting = useBackendValue(commands.finishAttention, "The setting for the end of the jobs");
  const on = setting.value ?? true;
  return (
    <SettingRow
      name="Tell me when jobs are done"
      hint={
        <>
          When the last job is done while Muxo is not the active window, a desktop notification says how they ended,
          and the taskbar button flashes until you bring Muxo up. The first time, the system may ask whether Muxo may
          show notifications. Under Linux it depends on the desktop how it shows.
          {setting.error && <span className="mt-1 block select-text text-destructive">{setting.error}</span>}
        </>
      }
      disabled={setting.value === null || setting.busy}
      onReset={on ? null : () => void setting.save(() => commands.setFinishAttention(true))}
    >
      <Switch
        checked={on}
        label="Tell me when the jobs are done"
        disabled={setting.value === null || setting.busy}
        onChange={(next) => void setting.save(() => commands.setFinishAttention(next))}
      />
    </SettingRow>
  );
}
