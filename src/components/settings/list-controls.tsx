import type { RuleSet_Serialize } from "@/bindings";
import { ArrowDown, ArrowUp, Trash2 } from "lucide-react";
import { Button } from "@/components/ui/button";

/** A change to a part of the draft rules, as a function of its current value. */
export type Update<T> = (update: (value: T) => T) => void;

/** Focuses a move button after its item moved, so arrow presses can follow the item. */
function focusMoved(group: string, index: number, delta: -1 | 1) {
  requestAnimationFrame(() => {
    const same = document.querySelector<HTMLButtonElement>(`[data-move="${group}-${index}-${delta}"]`);
    const other = document.querySelector<HTMLButtonElement>(`[data-move="${group}-${index}-${-delta}"]`);
    (same && !same.disabled ? same : other)?.focus();
  });
}

/** Up, down and remove for one item of an ordered list. */
export function ItemActions({
  group,
  index,
  count,
  label,
  disabled,
  onMove,
  onRemove,
}: {
  group: string;
  index: number;
  count: number;
  /** Names the item for screen readers, e.g. "audio slot 2". */
  label: string;
  disabled: boolean;
  onMove: (delta: -1 | 1) => void;
  onRemove: () => void;
}) {
  const move = (delta: -1 | 1) => {
    onMove(delta);
    focusMoved(group, index + delta, delta);
  };
  return (
    <span className="flex shrink-0 items-center">
      <Button
        size="icon"
        variant="ghost"
        className="size-7"
        data-move={`${group}-${index}--1`}
        aria-label={`Move ${label} up`}
        title="Move up"
        disabled={disabled || index === 0}
        onClick={() => move(-1)}
      >
        <ArrowUp aria-hidden />
      </Button>
      <Button
        size="icon"
        variant="ghost"
        className="size-7"
        data-move={`${group}-${index}-1`}
        aria-label={`Move ${label} down`}
        title="Move down"
        disabled={disabled || index === count - 1}
        onClick={() => move(1)}
      >
        <ArrowDown aria-hidden />
      </Button>
      <Button
        size="icon"
        variant="ghost"
        className="size-7"
        aria-label={`Remove ${label}`}
        title="Remove"
        disabled={disabled}
        onClick={onRemove}
      >
        <Trash2 aria-hidden />
      </Button>
    </span>
  );
}

/** What every page of Settings > Rules gets: the draft, the defaults (`null` until loaded) and a
 * way to change the draft. */
export type RulesEditorProps = {
  rules: RuleSet_Serialize;
  defaults: RuleSet_Serialize | null;
  disabled: boolean;
  onChange: Update<RuleSet_Serialize>;
};
