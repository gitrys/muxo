import { Plus } from "lucide-react";
import { Button } from "@/components/ui/button";
import { moveItem, removeAt, replaceAt } from "@/lib/rule-draft";
import { ItemActions } from "./list-controls";
import { FIELD } from "./settings-form";

/**
 * An ordered list of single values, best first (D184: the audio formats for "Best only"): each
 * row shows its rank, a text field, up, down and remove; "Add" appends an empty row. The backend
 * checks the rows when the rules are saved.
 */
export function RankedList({
  rows,
  label,
  header,
  placeholder,
  addLabel,
  group,
  disabled,
  onChange,
}: {
  rows: string[];
  /** Names the list for screen readers, e.g. "Audio formats". */
  label: string;
  header: string;
  placeholder: string;
  addLabel: string;
  /** Names the move group, so focus follows a moved row. */
  group: string;
  disabled: boolean;
  onChange: (rows: string[]) => void;
}) {
  return (
    <div className="flex flex-col gap-2 py-3">
      {rows.length > 0 && (
        <div role="table" aria-label={label} className="flex flex-col gap-1">
          <div
            role="row"
            className="flex items-center gap-2 text-2xs font-semibold uppercase tracking-wider text-muted-foreground"
          >
            <span role="columnheader" className="w-5 text-right" title="Rank: the topmost row wins">
              #
            </span>
            <span role="columnheader" className="w-64">
              {header}
            </span>
          </div>
          {rows.map((value, index) => (
            <div role="row" key={index} className="flex items-center gap-2">
              <span role="cell" className="w-5 text-right text-xs tabular-nums text-muted-foreground">
                {index + 1}.
              </span>
              <span role="cell">
                <input
                  type="text"
                  aria-label={`${header} of row ${index + 1}`}
                  placeholder={placeholder}
                  className={`${FIELD} w-64`}
                  disabled={disabled}
                  value={value}
                  onChange={(event) => onChange(replaceAt(rows, index, event.target.value))}
                />
              </span>
              <span role="cell">
                <ItemActions
                  group={group}
                  index={index}
                  count={rows.length}
                  label={`row ${index + 1} of ${label}`}
                  disabled={disabled}
                  onMove={(delta) => onChange(moveItem(rows, index, delta))}
                  onRemove={() => onChange(removeAt(rows, index))}
                />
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
        onClick={() => onChange([...rows, ""])}
      >
        <Plus aria-hidden />
        {addLabel}
      </Button>
    </div>
  );
}
