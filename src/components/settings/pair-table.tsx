import type { ReactNode } from "react";
import { ArrowRight, Plus, Trash2 } from "lucide-react";
import { Button } from "@/components/ui/button";
import { moveItem, removeAt, replaceAt } from "@/lib/rule-draft";
import { ItemActions } from "./list-controls";
import { FIELD } from "./settings-form";

type Column = { header: string; placeholder: string; width: string };

/**
 * Rows of "from → to" (style guide "Zuordnungstabelle"): subtitle codec → format, codec → label,
 * channel count → label. Each row has two fields and a remove button; "Add" appends an empty row.
 * With `ranked` the order counts: each row shows its rank and can move up and down (D45). The
 * backend checks the rows when the rules are saved.
 */
export function PairTable<A>({
  rows,
  label,
  from,
  to,
  addLabel,
  emptyRow,
  renderFrom,
  disabled,
  ranked,
  onChange,
}: {
  rows: [A, string][];
  /** Names the table for screen readers, e.g. "Codec names". */
  label: string;
  from: Column;
  to: Column;
  addLabel: string;
  emptyRow: [A, string];
  /** The field of the first column, for its value type (text, number). */
  renderFrom: (value: A, props: { ariaLabel: string; placeholder: string; className: string }, set: (value: A) => void) => ReactNode;
  disabled: boolean;
  /** The order is a rank: a rank number in front, up and down besides remove. Names the move group. */
  ranked?: string;
  onChange: (rows: [A, string][]) => void;
}) {
  return (
    <div className="flex flex-col gap-2 py-3">
      {rows.length > 0 && (
        <div role="table" aria-label={label} className="flex flex-col gap-1">
          <div
            role="row"
            className="flex items-center gap-2 text-2xs font-semibold uppercase tracking-wider text-muted-foreground"
          >
            {ranked && (
              <span role="columnheader" className="w-5 text-right" title="Rank: the topmost row wins">
                #
              </span>
            )}
            <span role="columnheader" className={from.width}>
              {from.header}
            </span>
            <span className="w-4" aria-hidden />
            <span role="columnheader" className={to.width}>
              {to.header}
            </span>
          </div>
          {rows.map(([first, second], index) => (
            <div role="row" key={index} className="flex items-center gap-2">
              {ranked && (
                <span role="cell" className="w-5 text-right text-xs tabular-nums text-muted-foreground">
                  {index + 1}.
                </span>
              )}
              <span role="cell">
                {renderFrom(
                  first,
                  {
                    ariaLabel: `${from.header} of row ${index + 1}`,
                    placeholder: from.placeholder,
                    className: `${FIELD} ${from.width}`,
                  },
                  (value) => onChange(replaceAt(rows, index, [value, second])),
                )}
              </span>
              <ArrowRight className="h-4 w-4 shrink-0 text-muted-foreground" aria-hidden />
              <span role="cell">
                <input
                  type="text"
                  aria-label={`${to.header} of row ${index + 1}`}
                  placeholder={to.placeholder}
                  className={`${FIELD} ${to.width}`}
                  disabled={disabled}
                  value={second}
                  onChange={(event) => onChange(replaceAt(rows, index, [first, event.target.value]))}
                />
              </span>
              <span role="cell">
                {ranked ? (
                  <ItemActions
                    group={ranked}
                    index={index}
                    count={rows.length}
                    label={`row ${index + 1} of ${label}`}
                    disabled={disabled}
                    onMove={(delta) => onChange(moveItem(rows, index, delta))}
                    onRemove={() => onChange(removeAt(rows, index))}
                  />
                ) : (
                  <Button
                    size="icon"
                    variant="ghost"
                    className="size-7"
                    aria-label={`Remove row ${index + 1} of ${label}`}
                    title="Remove"
                    disabled={disabled}
                    onClick={() => onChange(removeAt(rows, index))}
                  >
                    <Trash2 aria-hidden />
                  </Button>
                )}
              </span>
            </div>
          ))}
        </div>
      )}
      <Button
        size="sm"
        variant="outline"
        className="h-7 self-start px-2 text-xs"
        disabled={disabled}
        onClick={() => onChange([...rows, emptyRow])}
      >
        <Plus aria-hidden />
        {addLabel}
      </Button>
    </div>
  );
}

/** The first column as a text field (codec names). */
export function textFrom(disabled: boolean) {
  return (
    value: string,
    props: { ariaLabel: string; placeholder: string; className: string },
    set: (value: string) => void,
  ) => (
    <input
      type="text"
      aria-label={props.ariaLabel}
      placeholder={props.placeholder}
      className={props.className}
      disabled={disabled}
      value={value}
      onChange={(event) => set(event.target.value)}
    />
  );
}
