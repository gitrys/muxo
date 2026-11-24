import { Check } from "lucide-react";
import type { ColorScheme } from "@/bindings";
import { cn } from "@/lib/utils";
import { SCHEMES, schemeClassName } from "@/themes";

/** Three stripes (ground, card, accent) of a scheme, in its light or dark version. */
export function SchemeSwatch({ scheme, dark }: { scheme: ColorScheme; dark: boolean }) {
  return (
    <span aria-hidden className={cn(schemeClassName(scheme), dark && "dark", "flex h-5 overflow-hidden rounded-sm border")}>
      <span className="w-2.5 bg-background" />
      <span className="w-2.5 bg-card" />
      <span className="w-2.5 bg-primary" />
    </span>
  );
}

/**
 * Choice of colour scheme (D70) as tiles with a preview, taken over from the old app. The tiles wrap, so the
 * picker fits at any width. A radio group like SegmentedControl: arrow keys move the choice, only the chosen
 * tile is a tab stop. The chosen tile also shows a check mark, not only a colour.
 */
export function SchemePicker({
  value,
  dark,
  disabled,
  onChange,
}: {
  value: ColorScheme;
  /** Light or dark version of the previews: the one that shows now. */
  dark: boolean;
  disabled?: boolean;
  onChange: (scheme: ColorScheme) => void;
}) {
  const choose = (next: ColorScheme, target: HTMLElement) => {
    onChange(next);
    const tiles = target.parentElement?.querySelectorAll<HTMLButtonElement>("[role=radio]");
    tiles?.[SCHEMES.findIndex((s) => s.id === next)]?.focus();
  };
  return (
    <div
      role="radiogroup"
      aria-label="Color scheme"
      className="flex flex-wrap gap-2"
      onKeyDown={(event) => {
        const forward = event.key === "ArrowRight" || event.key === "ArrowDown";
        const back = event.key === "ArrowLeft" || event.key === "ArrowUp";
        if ((!forward && !back) || disabled) return;
        event.preventDefault();
        const index = SCHEMES.findIndex((s) => s.id === value);
        const next = SCHEMES[(index + (forward ? 1 : -1) + SCHEMES.length) % SCHEMES.length].id;
        choose(next, event.target as HTMLElement);
      }}
    >
      {SCHEMES.map((scheme) => {
        const chosen = scheme.id === value;
        return (
          <button
            key={scheme.id}
            type="button"
            role="radio"
            aria-checked={chosen}
            tabIndex={chosen ? 0 : -1}
            title={scheme.description}
            disabled={disabled}
            onClick={() => onChange(scheme.id)}
            className={cn(
              "inline-flex h-8 items-center gap-2 rounded-md border pr-2.5 pl-2 text-xs outline-hidden transition-colors",
              "focus-visible:ring-[3px] focus-visible:ring-ring/50 disabled:opacity-50",
              chosen
                ? "border-primary bg-primary/10 font-semibold text-foreground"
                : "bg-card text-muted-foreground hover:bg-accent hover:text-foreground",
            )}
          >
            <SchemeSwatch scheme={scheme.id} dark={dark} />
            {scheme.label}
            <Check aria-hidden className={cn("h-3.5 w-3.5 text-primary", !chosen && "invisible")} />
          </button>
        );
      })}
    </div>
  );
}
