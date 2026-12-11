import { useState, type KeyboardEvent } from "react";
import { ChevronDown } from "lucide-react";
import type { OnlineSource } from "@/bindings";
import { Popover, PopoverContent, PopoverTrigger } from "@/components/ui/popover";
import { ONLINE_SOURCES, sourceName } from "@/lib/subdl";
import { cn } from "@/lib/utils";

const FOCUS = "outline-hidden focus-visible:ring-2 focus-visible:ring-ring";

/** What the button says: the one service, or how many of all are ticked ("2 of 4", D199). */
export function pickerLabel(chosen: readonly OnlineSource[]): string {
  return chosen.length === 1 ? sourceName(chosen[0]) : `${chosen.length} of ${ONLINE_SOURCES.length}`;
}

/**
 * The services the Online subtitles tab searches (D199): a tick for each adds it to the search or
 * takes it out (one always stays), a click on a name searches only that one. Arrow keys move
 * between the ticks and names, Space ticks, Enter on a name picks it alone.
 * `noKey`: the services without a key, marked "(no key)".
 */
export function ServicePicker({
  chosen,
  noKey,
  disabled,
  onChange,
}: {
  chosen: readonly OnlineSource[];
  noKey: (source: OnlineSource) => boolean;
  disabled: boolean;
  onChange: (next: OnlineSource[]) => void;
}) {
  const [open, setOpen] = useState(false);
  const toggle = (source: OnlineSource) => {
    const next = chosen.includes(source) ? chosen.filter((s) => s !== source) : [...chosen, source];
    if (next.length > 0) onChange(ONLINE_SOURCES.filter((s) => next.includes(s)));
  };
  const only = (source: OnlineSource) => {
    setOpen(false);
    onChange([source]);
  };
  /** Up and Down move between the ticks and names of the list. */
  const move = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key !== "ArrowDown" && event.key !== "ArrowUp") return;
    const items = Array.from(event.currentTarget.querySelectorAll<HTMLElement>("input, button"));
    const at = items.findIndex((item) => item === document.activeElement);
    const step = event.key === "ArrowDown" ? 1 : -1;
    const next = items[(at + step + items.length) % items.length];
    event.preventDefault();
    next?.focus();
  };

  return (
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverTrigger
        aria-label="Search on"
        disabled={disabled}
        className={cn(
          "inline-flex h-8 items-center gap-1.5 rounded-md border bg-card px-2.5 text-sm disabled:cursor-not-allowed disabled:opacity-60",
          FOCUS,
        )}
      >
        {pickerLabel(chosen)}
        <ChevronDown className="h-3.5 w-3.5 text-muted-foreground" aria-hidden />
      </PopoverTrigger>
      <PopoverContent align="start" className="w-56 p-1">
        <div role="group" aria-label="Services to search" className="flex flex-col" onKeyDown={move}>
          {ONLINE_SOURCES.map((source) => {
            const name = sourceName(source);
            const on = chosen.includes(source);
            return (
              <div key={source} className="flex items-center gap-2 rounded-sm px-2 py-1 hover:bg-muted">
                <input
                  type="checkbox"
                  aria-label={`Search ${name}`}
                  checked={on}
                  disabled={on && chosen.length === 1}
                  title={on && chosen.length === 1 ? "One service always stays" : undefined}
                  onChange={() => toggle(source)}
                  className={cn("h-4 w-4 accent-primary", FOCUS)}
                />
                <button
                  type="button"
                  title={`Search only ${name}`}
                  onClick={() => only(source)}
                  className={cn("flex flex-1 items-baseline gap-1.5 rounded-sm text-left text-sm", FOCUS)}
                >
                  {name}
                  {noKey(source) && <span className="text-xs text-muted-foreground">(no key)</span>}
                </button>
              </div>
            );
          })}
        </div>
      </PopoverContent>
    </Popover>
  );
}
