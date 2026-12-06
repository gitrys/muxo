import type { ReactNode } from "react";
import { ChevronDown, ChevronRight } from "lucide-react";
import { DROP_FRAME } from "@/lib/drop-plan";
import { cn } from "@/lib/utils";

/**
 * The heading of a section in a list grouped like Main's file list (D160): Movies, a series, a
 * season. With `onSelect` the chevron alone collapses and the rest of the row selects the group
 * (D126); without it the whole row collapses.
 */
export function SectionHeader({
  group,
  label,
  count,
  expanded,
  onToggle,
  selected = false,
  onSelect,
  selectTitle,
  level = 1,
  dropRef,
  framed = false,
  menu,
}: {
  /** Which files a right-click on it acts on (D52). */
  group: string;
  label: string;
  count: number;
  expanded: boolean;
  onToggle: () => void;
  /** Shown on the right (D126). */
  selected?: boolean;
  /** Series and seasons: the row beside the chevron shows them on the right, the chevron alone
   * collapses (D126). Without it (Movies) the whole row collapses, as before. */
  onSelect?: () => void;
  /** The tooltip of the row beside the chevron; by default it shows the episodes. */
  selectTitle?: string;
  level?: 1 | 2;
  /** A drop zone for subtitles from the sidebar (a season, D60). */
  dropRef?: (el: Element | null) => void;
  /** A drop would land here. */
  framed?: boolean;
  /** A "⋯" with the menu of the section (UI audit P10), shown while the pointer or the focus is
   * on the heading and while it is open; its place is kept, so nothing moves. */
  menu?: ReactNode;
}) {
  const Chevron = expanded ? ChevronDown : ChevronRight;
  const text =
    level === 1 ? "text-xs font-bold tracking-wide text-foreground uppercase" : "text-xs font-semibold text-muted-foreground";
  const focus = "focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring";
  const menuSlot = menu !== undefined && (
    <span className="flex shrink-0 opacity-0 group-hover/section:opacity-100 focus-within:opacity-100 has-data-[state=open]:opacity-100">
      {menu}
    </span>
  );
  if (onSelect === undefined) {
    const toggle = (
      <button
        type="button"
        ref={dropRef}
        data-group={group}
        onClick={onToggle}
        aria-expanded={expanded}
        className={cn(
          framed && DROP_FRAME,
          "flex w-full min-w-0 items-center gap-1.5 rounded-md py-1 pr-2 text-left hover:bg-accent",
          focus,
          level === 1 ? "pl-1" : "pl-4",
          text,
        )}
      >
        <Chevron className="h-3.5 w-3.5 shrink-0" aria-hidden />
        <span className="truncate">{label}</span>
        <span className="ml-auto font-normal text-muted-foreground tabular-nums">{count}</span>
      </button>
    );
    return menu === undefined ? (
      toggle
    ) : (
      <div data-group={group} className="group/section flex w-full min-w-0 items-center">
        {toggle}
        {menuSlot}
      </div>
    );
  }
  return (
    <div
      ref={dropRef}
      data-group={group}
      className={cn(
        "group/section flex w-full items-center rounded-md border border-transparent",
        level === 1 ? "pl-0.5" : "pl-3.5",
        selected && "border-primary/50 bg-primary/10",
        framed && DROP_FRAME,
      )}
    >
      <button
        type="button"
        onClick={onToggle}
        aria-expanded={expanded}
        aria-label={`${expanded ? "Collapse" : "Expand"} ${label}`}
        title={expanded ? "Collapse" : "Expand"}
        className={cn("flex h-6 w-5 shrink-0 items-center justify-center rounded-md hover:bg-accent", focus, text)}
      >
        <Chevron className="h-3.5 w-3.5" aria-hidden />
      </button>
      <button
        type="button"
        onClick={onSelect}
        aria-pressed={selected}
        title={selectTitle ?? `Show all episodes of ${label}`}
        className={cn(
          "flex min-w-0 flex-1 items-center gap-1.5 rounded-md py-1 pr-2 pl-1 text-left hover:bg-accent",
          focus,
          text,
          selected && "text-foreground",
        )}
      >
        <span className="truncate">{label}</span>
        <span className="ml-auto font-normal text-muted-foreground tabular-nums">{count}</span>
      </button>
      {menuSlot}
    </div>
  );
}
