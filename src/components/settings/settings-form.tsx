import type { ReactNode } from "react";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

/** Shared look of the small fields in settings (style guide "Eingabe"). */
export const FIELD =
  "h-7 rounded-md border bg-background px-2 text-xs placeholder:text-muted-foreground focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-50";

/** A labelled group of settings rows in one card (style guide "Einstellungsgruppe"). */
export function SettingsSection({
  title,
  actions,
  children,
}: {
  title: ReactNode;
  /** Controls next to the title, e.g. move and delete for a profile. */
  actions?: ReactNode;
  children: ReactNode;
}) {
  return (
    <section className="flex flex-col gap-1.5">
      <div className="flex min-h-7 items-center gap-2">
        <h3 className="min-w-0 flex-1 text-2xs font-semibold uppercase tracking-wider text-muted-foreground">
          {title}
        </h3>
        {actions}
      </div>
      <div className="divide-y divide-border rounded-lg border bg-card px-4">{children}</div>
    </section>
  );
}

/** Marks a value that differs from its default (style guide "Geänderter Wert"). */
export function ChangedDot() {
  return (
    <span className="h-1.5 w-1.5 shrink-0 rounded-full bg-primary" title="Changed from default">
      <span className="sr-only">Changed from default</span>
    </span>
  );
}

/** Puts one value back to its default, in the draft (style guide "Geänderter Wert"). */
export function ResetButton({ name, disabled, onReset }: { name: string; disabled?: boolean; onReset: () => void }) {
  return (
    <Button
      size="sm"
      variant="ghost"
      className="h-7 shrink-0 px-2 text-xs"
      aria-label={`Reset ${name} to default`}
      disabled={disabled}
      onClick={onReset}
    >
      Reset
    </Button>
  );
}

/**
 * One setting: name and hint on the left, its control on the right or below (`stacked`). With
 * `onReset` the row is a simple value with a default: a dot marks it as changed, and "Reset" puts
 * it back.
 */
export function SettingRow({
  name,
  hint,
  stacked = false,
  onReset,
  disabled,
  children,
}: {
  name: string;
  hint?: ReactNode;
  stacked?: boolean;
  /** Set only while the value differs from its default. */
  onReset?: () => void;
  disabled?: boolean;
  children: ReactNode;
}) {
  return (
    <div
      data-setting={name}
      className={cn("flex gap-6 py-3", stacked ? "flex-col gap-2" : "items-center justify-between")}
    >
      <div className="flex min-w-0 flex-col gap-0.5">
        <span className="flex items-center gap-1.5 text-sm font-medium">
          {name}
          {onReset && <ChangedDot />}
          {/* Below the name the control takes the width, so "Reset" goes next to the name. */}
          {stacked && onReset && <ResetButton name={name} disabled={disabled} onReset={onReset} />}
        </span>
        {hint && <span className="text-xs text-muted-foreground">{hint}</span>}
      </div>
      {stacked ? (
        children
      ) : (
        <span className="flex shrink-0 items-center gap-2">
          {onReset && <ResetButton name={name} disabled={disabled} onReset={onReset} />}
          {children}
        </span>
      )}
    </div>
  );
}

/** An on/off setting, drawn like the keep switch of the track table. */
export function Switch({
  checked,
  label,
  disabled,
  onChange,
}: {
  checked: boolean;
  label: string;
  disabled?: boolean;
  onChange: (checked: boolean) => void;
}) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      disabled={disabled}
      onClick={() => onChange(!checked)}
      className="inline-flex shrink-0 items-center gap-1.5 rounded-md px-1 py-0.5 text-xs outline-hidden hover:bg-accent focus-visible:ring-[3px] focus-visible:ring-ring/50 disabled:opacity-50"
    >
      <span
        aria-hidden
        className={cn(
          "relative h-4 w-7 shrink-0 rounded-pill transition-colors",
          checked ? "bg-success" : "bg-muted-foreground/40",
        )}
      >
        <span
          className={cn(
            "absolute top-0.5 h-3 w-3 rounded-pill bg-background transition-all",
            checked ? "left-3.5" : "left-0.5",
          )}
        />
      </span>
      {checked ? "On" : "Off"}
    </button>
  );
}
