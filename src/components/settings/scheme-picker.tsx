import type { ReactNode } from "react";
import { Check, SlidersHorizontal } from "lucide-react";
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

export interface Tile<T extends string> {
  value: T;
  label: string;
  /** Tooltip, e.g. the scheme's description. */
  title?: string;
  /** Decorative preview left of the label. */
  preview: ReactNode;
}

/**
 * Single choice as tiles with a preview (D76, D77), taken over from the old app. The tiles wrap, so the picker
 * fits at any width. A radio group like SegmentedControl: arrow keys move the choice, only the chosen tile is a
 * tab stop. The chosen tile also shows a check mark, not only a colour.
 */
export function TilePicker<T extends string>({
  tiles,
  value,
  label,
  disabled,
  onChange,
}: {
  tiles: readonly Tile<T>[];
  value: T;
  label: string;
  disabled?: boolean;
  onChange: (value: T) => void;
}) {
  const choose = (next: T, target: HTMLElement) => {
    onChange(next);
    const buttons = target.parentElement?.querySelectorAll<HTMLButtonElement>("[role=radio]");
    buttons?.[tiles.findIndex((t) => t.value === next)]?.focus();
  };
  return (
    <div
      role="radiogroup"
      aria-label={label}
      className="flex flex-wrap gap-2"
      onKeyDown={(event) => {
        const forward = event.key === "ArrowRight" || event.key === "ArrowDown";
        const back = event.key === "ArrowLeft" || event.key === "ArrowUp";
        if ((!forward && !back) || disabled) return;
        event.preventDefault();
        const index = tiles.findIndex((t) => t.value === value);
        const next = tiles[(index + (forward ? 1 : -1) + tiles.length) % tiles.length].value;
        choose(next, event.target as HTMLElement);
      }}
    >
      {tiles.map((tile) => {
        const chosen = tile.value === value;
        return (
          <button
            key={tile.value}
            type="button"
            role="radio"
            aria-checked={chosen}
            tabIndex={chosen ? 0 : -1}
            title={tile.title}
            disabled={disabled}
            onClick={() => onChange(tile.value)}
            className={cn(
              "inline-flex h-8 items-center gap-2 rounded-md border pr-2.5 pl-2 text-xs outline-hidden transition-colors",
              "focus-visible:ring-[3px] focus-visible:ring-ring/50 disabled:opacity-50",
              chosen
                ? "border-primary bg-primary/10 font-semibold text-foreground"
                : "bg-card text-muted-foreground hover:bg-accent hover:text-foreground",
            )}
          >
            {tile.preview}
            {tile.label}
            <Check aria-hidden className={cn("h-3.5 w-3.5 text-primary", !chosen && "invisible")} />
          </button>
        );
      })}
    </div>
  );
}

/** Value of the scheme picker's last tile, the Custom look (D77); not a scheme of its own. */
export const CUSTOM_TILE = "custom";

/**
 * Choice of colour scheme (D76). With `customBase` it ends with a "Custom" tile (D77) that previews the colours
 * of its base scheme.
 */
export function SchemePicker<T extends ColorScheme | typeof CUSTOM_TILE>({
  value,
  label,
  dark,
  customBase,
  disabled,
  onChange,
}: {
  value: T;
  label: string;
  /** Light or dark version of the previews: the one that shows now. */
  dark: boolean;
  /** Offer the Custom tile, showing this base scheme's colours. */
  customBase?: ColorScheme;
  disabled?: boolean;
  onChange: (value: T) => void;
}) {
  const tiles: Tile<T>[] = SCHEMES.map((scheme) => ({
    value: scheme.id as T,
    label: scheme.label,
    title: scheme.description,
    preview: <SchemeSwatch scheme={scheme.id} dark={dark} />,
  }));
  if (customBase !== undefined) {
    tiles.push({
      value: CUSTOM_TILE as T,
      label: "Custom",
      title: "Colours of a scheme with your own font and corners",
      preview: (
        <span className="inline-flex items-center gap-1">
          <SchemeSwatch scheme={customBase} dark={dark} />
          <SlidersHorizontal aria-hidden className="h-3.5 w-3.5" />
        </span>
      ),
    });
  }
  return <TilePicker tiles={tiles} value={value} label={label} disabled={disabled} onChange={onChange} />;
}
