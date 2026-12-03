import { useEffect } from "react";
import { CircleAlert, LoaderCircle, TriangleAlert } from "lucide-react";
import { usePower } from "@/hooks/use-power";
import { cn } from "@/lib/utils";
import { AFTER_JOBS_CHOICES, afterJobsLabel, offerNote, offerOf } from "@/lib/power";
import { SegmentedControl, SettingRow, SettingsSection, Switch } from "./settings-form";

/** Settings › Power (D133, D134): what the PC does while jobs run and once they are done. */
export function PowerSettings() {
  const power = usePower();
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
        <SettingRow
          name="Then"
          hint={
            <>
              After a remux or Quick-Edit, once no job waits or runs any more (an analysis beside it is waited for).
              Muxo counts down 60 seconds first, so you can still cancel; a new job stops the countdown. Failed jobs
              stay in the list for the next start. The choice stays until you change it.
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
      </SettingsSection>
    </div>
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
