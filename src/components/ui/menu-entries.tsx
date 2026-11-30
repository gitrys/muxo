import type { MouseEvent, ReactElement } from "react";
import type { LucideIcon } from "lucide-react";
import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuSeparator,
  ContextMenuTrigger,
} from "@/components/ui/context-menu";
import { DropdownMenuItem, DropdownMenuSeparator } from "@/components/ui/dropdown-menu";
import { keepsBrowserMenu } from "@/lib/browser-menu";

/**
 * One entry of a menu that opens both from "⋯" and by a right-click (D94): written once as data,
 * drawn by `DropdownMenuEntries` and `ContextMenuEntries`, so the two never drift apart (as the
 * file list does with one list for both, D52).
 */
export type MenuEntry =
  | {
      kind: "item";
      key: string;
      label: string;
      icon: LucideIcon;
      onSelect: () => void;
      /** Why it cannot be chosen now; shown as its tooltip and read out with it. */
      blocked?: string | null;
      /** Off without a reason worth saying (e.g. nothing to do). */
      disabled?: boolean;
      /** A tooltip while it can be chosen. */
      hint?: string;
      destructive?: boolean;
    }
  | { kind: "separator"; key: string }
  /** A line of text under the entries, e.g. why they are blocked. */
  | { kind: "note"; key: string; text: string };

const DESTRUCTIVE = "text-destructive focus:text-destructive";
const NOTE = "max-w-64 px-2 pb-1.5 text-xs text-muted-foreground";

function itemProps(entry: Extract<MenuEntry, { kind: "item" }>) {
  const blocked = entry.blocked ?? null;
  return {
    disabled: blocked !== null || entry.disabled === true,
    title: blocked ?? entry.hint,
    onSelect: entry.onSelect,
    className: entry.destructive ? DESTRUCTIVE : undefined,
    children: (
      <>
        <entry.icon aria-hidden />
        {entry.label}
        {blocked !== null && <span className="sr-only">: {blocked}</span>}
      </>
    ),
  };
}

/** The entries inside a `DropdownMenuContent` ("⋯"). */
export function DropdownMenuEntries({ entries }: { entries: readonly MenuEntry[] }) {
  return entries.map((entry) =>
    entry.kind === "item" ? (
      <DropdownMenuItem key={entry.key} {...itemProps(entry)} />
    ) : entry.kind === "separator" ? (
      <DropdownMenuSeparator key={entry.key} />
    ) : (
      <p key={entry.key} className={NOTE}>
        {entry.text}
      </p>
    ),
  );
}

/**
 * For `onContextMenuCapture` on a right-click area: in a text field or on selectable text the
 * area's menu stays shut and the browser's (cut, copy, paste) opens, as everywhere (D94). Stopping
 * the event here keeps it from the area's own handler and from the app's "no browser menu".
 */
export function skipInTextPlaces(event: MouseEvent) {
  if (keepsBrowserMenu(event.target instanceof Element ? event.target : null)) event.stopPropagation();
}

/**
 * A right-click on `children` opens `entries` (D94), the same as its "⋯" menu; `null`: no menu
 * of its own there.
 */
export function ContextMenuArea({
  entries,
  children,
}: {
  entries: readonly MenuEntry[] | null;
  children: ReactElement;
}) {
  if (entries === null) return children;
  return (
    <ContextMenu>
      <ContextMenuTrigger asChild onContextMenuCapture={skipInTextPlaces}>
        {children}
      </ContextMenuTrigger>
      <ContextMenuContent>
        <ContextMenuEntries entries={entries} />
      </ContextMenuContent>
    </ContextMenu>
  );
}

/** The same entries inside a `ContextMenuContent` (right-click). */
export function ContextMenuEntries({ entries }: { entries: readonly MenuEntry[] }) {
  return entries.map((entry) =>
    entry.kind === "item" ? (
      <ContextMenuItem key={entry.key} {...itemProps(entry)} />
    ) : entry.kind === "separator" ? (
      <ContextMenuSeparator key={entry.key} />
    ) : (
      <p key={entry.key} className={NOTE}>
        {entry.text}
      </p>
    ),
  );
}
