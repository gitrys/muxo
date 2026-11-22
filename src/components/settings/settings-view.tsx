import { useState } from "react";
import { CircleAlert, LoaderCircle, RotateCcw, Save } from "lucide-react";
import { Button } from "@/components/ui/button";
import type { useRules } from "@/hooks/use-rules";
import { ProfilesEditor } from "./profiles-editor";

type Rules = ReturnType<typeof useRules>;

/**
 * The settings: navigation on the left, the chosen page on the right, and a bar to save the rules
 * (D26: saved on purpose, since a change makes every proposal again). 3d-1 has the profiles only.
 */
export function SettingsView({ rules }: { rules: Rules }) {
  return (
    <div className="flex min-h-full">
      <nav aria-label="Settings" className="flex w-52 shrink-0 flex-col gap-1 border-r px-3 py-4">
        <h2 className="text-base font-bold">Settings</h2>
        <p className="text-xs text-muted-foreground">Saved rules apply to every file in the list.</p>
        <h3 className="mt-4 px-2 text-2xs font-semibold uppercase tracking-wider text-muted-foreground">Rules</h3>
        <ul>
          <li>
            <button
              type="button"
              aria-current="page"
              className="w-full rounded-md bg-accent px-2 py-1 text-left text-sm font-semibold outline-hidden focus-visible:ring-[3px] focus-visible:ring-ring/50"
            >
              Profiles
            </button>
          </li>
        </ul>
      </nav>

      <div className="flex min-w-0 flex-1 flex-col">
        <div className="flex-1 px-6 py-4">
          <div className="flex max-w-[52rem] flex-col gap-5">
            <header className="flex items-start gap-3">
              <div className="flex min-w-0 flex-1 flex-col gap-1">
                <span className="text-xs text-muted-foreground">Rules</span>
                <h2 className="text-xl font-bold">Profiles</h2>
                <p className="text-sm text-muted-foreground">
                  Which audio and subtitle tracks to keep, in which order, by the original language of the file. The
                  first profile that names the original language applies, otherwise the first one without languages.
                </p>
              </div>
              <ResetAllButton disabled={rules.busy || rules.draft === null} onReset={() => void rules.reset()} />
            </header>
            {rules.draft === null ? (
              rules.error === null && (
                <p className="flex items-center gap-2 text-sm text-muted-foreground">
                  <LoaderCircle className="h-4 w-4 animate-spin text-primary" aria-hidden />
                  Loading the rules…
                </p>
              )
            ) : (
              <ProfilesEditor rules={rules.draft} defaults={rules.defaults} disabled={rules.busy} onChange={rules.change} />
            )}
          </div>
        </div>
        <SaveBar rules={rules} />
      </div>
    </div>
  );
}

/** Resets after a second click, since it replaces every rule. */
function ResetAllButton({ disabled, onReset }: { disabled: boolean; onReset: () => void }) {
  const [asking, setAsking] = useState(false);
  if (!asking) {
    return (
      <Button size="sm" variant="ghost" className="shrink-0" disabled={disabled} onClick={() => setAsking(true)}>
        <RotateCcw aria-hidden />
        Reset to defaults
      </Button>
    );
  }
  return (
    <span role="group" aria-label="Reset all rules to the defaults?" className="flex shrink-0 items-center gap-2">
      <span className="text-xs text-muted-foreground">Replace all rules with the defaults?</span>
      <Button
        size="sm"
        variant="destructive"
        autoFocus
        disabled={disabled}
        onClick={() => {
          setAsking(false);
          onReset();
        }}
      >
        Reset
      </Button>
      <Button size="sm" variant="ghost" onClick={() => setAsking(false)}>
        Cancel
      </Button>
    </span>
  );
}

function SaveBar({ rules }: { rules: Rules }) {
  return (
    <div className="sticky bottom-0 flex flex-col gap-2 border-t bg-card px-6 py-2.5">
      {rules.error && (
        <div
          role="alert"
          className="flex items-start gap-2.5 rounded-lg border border-destructive bg-destructive/10 px-3 py-2 text-sm"
        >
          <CircleAlert className="mt-0.5 h-4 w-4 shrink-0 text-destructive" aria-hidden />
          <span className="select-text">{rules.error}</span>
        </div>
      )}
      <div className="flex items-center gap-2">
        <span role="status" className="text-xs text-muted-foreground">
          {rules.busy ? "Saving…" : rules.changed ? "Unsaved changes" : "All changes saved"}
        </span>
        <Button
          size="sm"
          variant="ghost"
          className="ml-auto"
          disabled={!rules.changed || rules.busy}
          onClick={rules.discard}
        >
          Discard
        </Button>
        <Button size="sm" disabled={!rules.changed || rules.busy} onClick={() => void rules.save()}>
          <Save aria-hidden />
          Save rules
        </Button>
      </div>
    </div>
  );
}
