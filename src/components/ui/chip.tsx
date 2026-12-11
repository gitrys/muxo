import type { ComponentProps, ReactNode } from "react";
import { Check } from "lucide-react";
import { cn } from "@/lib/utils";

/**
 * The chips and pills of the style guide as components (section 6; audit 2026-12-11 ta05 D2, G14).
 * Build new ones from these instead of copying class strings.
 */

export type PillTone = "neutral" | "primary" | "success" | "warning" | "destructive";
export type PillVariant = "filled" | "outlined";

const PILL = "inline-flex shrink-0 items-center rounded-pill px-1.5 text-2xs font-medium";

// Coloured text only on its 15 % tint (style guide 2.2); outlined for "guessed" (Vorschlags-Pill).
const PILL_TONE: Record<PillTone, Record<PillVariant, string>> = {
  neutral: { filled: "bg-muted text-muted-foreground", outlined: "border text-muted-foreground" },
  primary: { filled: "bg-primary/15 text-primary", outlined: "border border-primary/60 text-primary" },
  success: { filled: "bg-success/15 text-success", outlined: "border border-success/50 text-success" },
  warning: { filled: "bg-warning/15 text-warning", outlined: "border border-warning/50 text-warning" },
  destructive: { filled: "bg-destructive/15 text-destructive", outlined: "border border-destructive/50 text-destructive" },
};

/** The classes of a pill, for the few places that need them as a string (a list of pills as data). */
export function pillClass(tone: PillTone = "neutral", variant: PillVariant = "filled"): string {
  return cn(PILL, PILL_TONE[tone][variant]);
}

/**
 * A small label: a kind (Full, SDH), a property (HI, VI) or a state. Meaning colours only for a
 * meaning (style guide 1.2): an HI flag is `neutral`, "check this" is `warning`.
 */
export function Pill({
  tone = "neutral",
  variant = "filled",
  className,
  ...props
}: ComponentProps<"span"> & { tone?: PillTone; variant?: PillVariant }) {
  return <span className={cn(pillClass(tone, variant), className)} {...props} />;
}

const CHIP =
  "inline-flex h-7 shrink-0 items-center gap-1.5 rounded-pill border px-2.5 text-xs outline-hidden focus-visible:ring-2 focus-visible:ring-ring";
const CHIP_ON = "border-foreground bg-foreground font-semibold text-background";
const CHIP_OFF = "border-border hover:bg-muted";

/**
 * One option of a filter where one is active at a time (file list, TMDB matches): filled when
 * active, with an optional count.
 */
export function FilterChip({
  active,
  count,
  className,
  children,
  ...props
}: Omit<ComponentProps<"button">, "type"> & { active: boolean; count?: ReactNode }) {
  return (
    <button type="button" aria-pressed={active} className={cn(CHIP, active ? CHIP_ON : CHIP_OFF, className)} {...props}>
      {children}
      {count !== undefined && <span className="tabular-nums opacity-70">{count}</span>}
    </button>
  );
}

/**
 * One of several options that can be on together (languages of a search): tinted with a tick when
 * on; the tick keeps its place when off, so nothing moves.
 */
export function ToggleChip({
  on,
  className,
  children,
  ...props
}: Omit<ComponentProps<"button">, "type"> & { on: boolean }) {
  return (
    <button
      type="button"
      aria-pressed={on}
      className={cn(
        CHIP,
        "gap-1 pr-2.5 pl-2",
        on ? "border-primary bg-primary/10 font-semibold text-foreground" : "border-border bg-card text-muted-foreground hover:bg-accent",
        className,
      )}
      {...props}
    >
      <Check className={cn("h-3.5 w-3.5", !on && "opacity-0")} aria-hidden />
      {children}
    </button>
  );
}
