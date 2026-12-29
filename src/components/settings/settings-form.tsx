import { useRef, useState, type ReactNode } from "react";
import { ChevronRight, CircleAlert } from "lucide-react";
import { Button } from "@/components/ui/button";
import { LINKED_FRAME } from "@/lib/linked";
import { digitsOf } from "@/lib/rule-draft";
import { cn } from "@/lib/utils";

/** Shared look of the small fields in settings (style guide "Eingabe"). */
export const FIELD =
  "h-7 rounded-md border bg-background px-2 text-xs placeholder:text-muted-foreground focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-50";

/** A labelled group of settings rows in one card (style guide "Einstellungsgruppe"). */
export function SettingsSection({
  id,
  title,
  actions,
  onReset,
  disabled,
  children,
}: {
  /** An anchor a link can open the page at, e.g. from a notice (D46). */
  id?: string;
  title: ReactNode;
  /** Controls next to the title, e.g. move and delete for a profile. */
  actions?: ReactNode;
  /**
   * A function while the section differs from its default (D26, reset per part): a dot marks it and
   * "Reset" puts the whole section back, in the draft. `null` while it is at its default: both keep
   * their place unseen, so nothing moves when they appear. Left out: the section has no reset.
   * Needs a text `title` for the button's name.
   */
  onReset?: (() => void) | null;
  disabled?: boolean;
  children: ReactNode;
}) {
  return (
    // Framed for a moment when a link opened it (D54 addendum); the offset keeps the frame off
    // the title and the card.
    <section
      id={id}
      className={cn(
        "flex scroll-mt-4 flex-col gap-1.5 rounded-lg ring-offset-4 ring-offset-background",
        LINKED_FRAME,
      )}
    >
      <div className="flex min-h-7 items-center gap-2">
        <h3 className="flex min-w-0 flex-1 items-center gap-1.5 text-2xs font-semibold uppercase tracking-wider text-muted-foreground">
          {title}
          {onReset !== undefined && <ChangedDot hidden={onReset === null} />}
        </h3>
        {onReset !== undefined && (
          <ResetButton name={typeof title === "string" ? title : "section"} disabled={disabled} onReset={onReset} />
        )}
        {actions}
      </div>
      <div className="divide-y divide-border rounded-lg border bg-card px-4">{children}</div>
    </section>
  );
}

/**
 * Marks a value that differs from its default (style guide "Geänderter Wert"). `hidden`: the value
 * is at its default; the dot keeps its place unseen.
 */
export function ChangedDot({ hidden = false }: { hidden?: boolean }) {
  if (hidden) return <span className="invisible h-1.5 w-1.5 shrink-0" aria-hidden />;
  return (
    <span className="h-1.5 w-1.5 shrink-0 rounded-full bg-primary" title="Changed from default">
      <span className="sr-only">Changed from default</span>
    </span>
  );
}

/**
 * Puts one value back to its default, in the draft (style guide "Geänderter Wert"). `onReset`
 * `null`: the value is at its default; the button keeps its place unseen and out of reach, so a
 * text beside it never wraps anew when it appears.
 */
export function ResetButton({
  name,
  disabled,
  onReset,
}: {
  name: string;
  disabled?: boolean;
  onReset: (() => void) | null;
}) {
  const unseen = onReset === null;
  return (
    <Button
      size="sm"
      variant="ghost"
      className={cn("h-7 shrink-0 px-2 text-xs", unseen && "invisible")}
      aria-label={`Reset ${name} to default`}
      aria-hidden={unseen || undefined}
      tabIndex={unseen ? -1 : undefined}
      disabled={disabled || unseen}
      onClick={onReset ?? undefined}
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
  /**
   * A function while the value differs from its default; `null` while it is at its default (dot
   * and "Reset" keep their place unseen, so nothing wraps or grows when they appear); left out
   * for a setting without a default.
   */
  onReset?: (() => void) | null;
  disabled?: boolean;
  children: ReactNode;
}) {
  const resettable = onReset !== undefined;
  return (
    <div
      data-setting={name}
      className={cn("flex gap-6 py-3", stacked ? "flex-col gap-2" : "items-center justify-between")}
    >
      <div className="flex min-w-0 flex-col gap-0.5">
        <span className="flex items-center gap-1.5 text-sm font-medium">
          {name}
          {resettable && <ChangedDot hidden={onReset === null} />}
          {/* Below the name the control takes the width, so "Reset" goes next to the name. */}
          {stacked && resettable && <ResetButton name={name} disabled={disabled} onReset={onReset} />}
        </span>
        {hint && <div className="text-xs text-muted-foreground">{hint}</div>}
      </div>
      {stacked ? (
        children
      ) : (
        <span className="flex shrink-0 items-center gap-2">
          {resettable && <ResetButton name={name} disabled={disabled} onReset={onReset} />}
          {children}
        </span>
      )}
    </div>
  );
}

/** A long hint: what most people need stays visible, the rest opens with "More" (D225). */
export function LongHint({ children, more }: { children: ReactNode; more: string[] }) {
  return (
    <>
      {children}
      <details className="group">
        <summary
          className={cn(
            "flex w-fit cursor-pointer list-none items-center gap-0.5 rounded-sm py-0.5 font-medium text-foreground",
            "focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring [&::-webkit-details-marker]:hidden",
          )}
        >
          <ChevronRight className="h-3.5 w-3.5 transition-transform group-open:rotate-90" aria-hidden />
          More
        </summary>
        <ul className="flex list-disc flex-col gap-0.5 pt-0.5 pb-1 pl-5">
          {more.map((text) => (
            <li key={text}>{text}</li>
          ))}
        </ul>
      </details>
    </>
  );
}

/**
 * An on/off setting, shaped like the keep switch of the track table but in the scheme's accent
 * (D91): "on" here is not "good" or "keep", which is what green says there.
 */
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
      className="inline-flex shrink-0 items-center gap-1.5 rounded-md px-1 py-0.5 text-xs outline-hidden hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-50"
    >
      <span
        aria-hidden
        className={cn(
          "relative h-4 w-7 shrink-0 rounded-pill transition-colors",
          checked ? "bg-primary" : "bg-muted-foreground/40",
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

/**
 * A whole number (style guide "Zahlenfeld"): text field that drops anything but digits, so no
 * spin buttons. While the field is empty the value stays as it was; leaving it empty shows the
 * value again.
 */
export function NumberField({
  value,
  label,
  maxLength,
  disabled,
  onChange,
}: {
  value: number;
  label: string;
  maxLength: number;
  disabled?: boolean;
  onChange: (value: number) => void;
}) {
  const [text, setText] = useState(String(value));
  // A value changed elsewhere (reset, discard) wins over what was typed.
  const shown = text === "" || digitsOf(text) === value ? text : String(value);
  return (
    <input
      type="text"
      inputMode="numeric"
      aria-label={label}
      maxLength={maxLength}
      className={`${FIELD} w-16 text-right tabular-nums`}
      disabled={disabled}
      value={shown}
      onChange={(event) => {
        const digits = event.target.value.replace(/\D/g, "");
        setText(digits);
        const number = digitsOf(digits);
        if (number !== null) onChange(number);
      }}
      onBlur={() => {
        if (text === "") setText(String(value));
      }}
    />
  );
}

/**
 * A choice among a few short options (style guide "Segment-Umschalter"): a radio group, ← / →
 * move the choice, only the chosen segment is a tab stop.
 */
export function SegmentedControl<T extends string>({
  value,
  options,
  label,
  disabled,
  onChange,
}: {
  value: T;
  /** `disabled` greys out one choice (never the chosen one, so the group keeps its tab stop);
   * `title` says why. */
  options: { value: T; label: string; disabled?: boolean; title?: string }[];
  label: string;
  disabled?: boolean;
  onChange: (value: T) => void;
}) {
  const open = (o: { value: T; disabled?: boolean }) => o.value === value || !o.disabled;
  const choose = (next: T, target: HTMLElement) => {
    onChange(next);
    const buttons = target.parentElement?.querySelectorAll<HTMLButtonElement>("[role=radio]");
    buttons?.[options.findIndex((o) => o.value === next)]?.focus();
  };
  return (
    <div
      role="radiogroup"
      aria-label={label}
      className="inline-flex rounded-lg bg-muted p-0.5"
      onKeyDown={(event) => {
        const step = event.key === "ArrowRight" ? 1 : event.key === "ArrowLeft" ? -1 : 0;
        if (step === 0 || disabled) return;
        event.preventDefault();
        const index = options.findIndex((o) => o.value === value);
        // The next choice that is not greyed out; the chosen one always is open, so one is found.
        for (let i = 1; i <= options.length; i++) {
          const next = options[(index + step * i + options.length * i) % options.length];
          if (open(next)) {
            if (next.value !== value) choose(next.value, event.target as HTMLElement);
            break;
          }
        }
      }}
    >
      {options.map((option) => {
        const chosen = option.value === value;
        return (
          <button
            key={option.value}
            type="button"
            role="radio"
            aria-checked={chosen}
            tabIndex={chosen ? 0 : -1}
            disabled={disabled || !open(option)}
            title={option.title}
            onClick={() => onChange(option.value)}
            className={cn(
              "h-7 rounded-md px-3 text-xs outline-hidden focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-50",
              chosen ? "bg-card font-semibold text-foreground shadow-sm" : "text-muted-foreground hover:text-foreground",
            )}
          >
            {option.label}
          </button>
        );
      })}
    </div>
  );
}

/**
 * A template field with its placeholders (without braces) as buttons that put one in at the
 * cursor (D127, D130). `className` sets the width of the field.
 */
export function TemplateField({
  label,
  value,
  placeholders,
  disabled,
  onChange,
  className,
  placeholder,
  maxLength,
}: {
  label: string;
  value: string;
  placeholders: readonly string[];
  disabled?: boolean;
  onChange: (value: string) => void;
  className?: string;
  placeholder?: string;
  maxLength?: number;
}) {
  const input = useRef<HTMLInputElement>(null);
  const insert = (name: string) => {
    const field = input.current;
    const text = `{${name}}`;
    const start = field?.selectionStart ?? value.length;
    const end = field?.selectionEnd ?? value.length;
    onChange(value.slice(0, start) + text + value.slice(end));
    // The cursor after the placeholder, once the field shows the new value.
    requestAnimationFrame(() => {
      field?.focus();
      field?.setSelectionRange(start + text.length, start + text.length);
    });
  };
  return (
    <div className="flex flex-col gap-2">
      <input
        ref={input}
        type="text"
        spellCheck={false}
        aria-label={label}
        placeholder={placeholder}
        maxLength={maxLength}
        className={cn(FIELD, "font-mono", className)}
        disabled={disabled}
        value={value}
        onChange={(event) => onChange(event.target.value)}
      />
      <div className="flex flex-wrap gap-1.5" role="group" aria-label={`${label} placeholders`}>
        {placeholders.map((name) => (
          <button
            key={name}
            type="button"
            disabled={disabled}
            onClick={() => insert(name)}
            className="h-6 rounded-pill border bg-muted px-2 font-mono text-2xs text-muted-foreground outline-hidden hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-50"
          >
            {`{${name}}`}
          </button>
        ))}
      </div>
    </div>
  );
}

/**
 * Where a page that saves by itself stands (W8, D207): saving, waiting for the pause, or saved. A
 * refusal shows its message, and the changes can be taken back.
 */
export function SaveLine({
  busy,
  changed,
  error,
  onDiscard,
}: {
  busy: boolean;
  changed: boolean;
  error: string | null;
  onDiscard: () => void;
}) {
  return (
    <div className="flex flex-col gap-2">
      {error !== null && (
        <p role="alert" className="flex items-center gap-1.5 text-xs text-destructive">
          <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
          <span className="flex-1">Not saved: {error}</span>
          {changed && (
            <Button size="sm" variant="ghost" className="shrink-0" disabled={busy} onClick={onDiscard}>
              Undo these changes
            </Button>
          )}
        </p>
      )}
      <span role="status" className="text-xs text-muted-foreground">
        {busy ? "Saving…" : changed ? (error !== null ? "Not saved" : "Saving soon…") : "Saved"}
      </span>
    </div>
  );
}
