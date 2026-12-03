import { CircleAlert, LoaderCircle } from "lucide-react";
import { usePower } from "@/hooks/use-power";
import { SettingRow, SettingsSection, Switch } from "./settings-form";

/** Settings › Power (D133): what the PC does while jobs run. */
export function PowerSettings() {
  const power = usePower();
  const state = power.state;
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
