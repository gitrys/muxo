import { useState } from "react";
import { Plus } from "lucide-react";
import { Button } from "@/components/ui/button";
import type { Unnamed } from "@/lib/seen-values";

/**
 * Values seen in analysed files that a name table has no row for (D46), next to the table: each
 * with the number of files and "+" for a new row with it. "Forget" empties the remembered values
 * after a question in place.
 */
export function SeenWithoutName({
  title = "Seen without a name",
  addHint = "Add a row for it; then give it a name",
  items,
  what,
  anySeen,
  error,
  disabled,
  onAdd,
  onForget,
}: {
  /** The heading; a ranked list says "Seen, not ranked". */
  title?: string;
  /** The tooltip of "+". */
  addHint?: string;
  items: Unnamed[];
  /** What the table names, for the empty text ("channel count", "codec"). */
  what: string;
  /** Whether any value was seen at all; else there is nothing to forget. */
  anySeen: boolean;
  error: string | null;
  disabled: boolean;
  onAdd: (value: string) => void;
  onForget: () => void;
}) {
  const [asking, setAsking] = useState(false);
  return (
    <section aria-label={title} className="flex w-72 shrink-0 flex-col gap-2 py-3">
      <h4 className="text-2xs font-semibold tracking-wider text-muted-foreground uppercase">{title}</h4>
      {error !== null ? (
        <p role="alert" className="text-xs text-destructive select-text">
          {error}
        </p>
      ) : items.length === 0 ? (
        <p className="text-xs text-muted-foreground">
          {anySeen ? `Every ${what} seen in analysed files has a row.` : "Nothing seen yet: analysed files fill this list."}
        </p>
      ) : (
        <ul className="flex flex-col gap-1">
          {items.map((item) => (
            <li key={item.value} className="flex items-center gap-2 text-sm">
              <span className="min-w-0 flex-1 truncate" title={item.label}>
                {item.label}
              </span>
              <span className="shrink-0 text-xs text-muted-foreground tabular-nums">
                in {item.files} {item.files === 1 ? "file" : "files"}
              </span>
              <Button
                size="icon"
                variant="ghost"
                className="size-7"
                aria-label={`Add a row for ${item.label}`}
                title={addHint}
                disabled={disabled}
                onClick={() => onAdd(item.value)}
              >
                <Plus aria-hidden />
              </Button>
            </li>
          ))}
        </ul>
      )}
      {anySeen &&
        (asking ? (
          <span className="flex items-center gap-1 text-xs">
            <span className="text-muted-foreground">Forget all values seen?</span>
            <Button
              size="sm"
              variant="ghost"
              className="h-7 px-2 text-xs"
              autoFocus
              onClick={() => {
                setAsking(false);
                onForget();
              }}
            >
              Forget
            </Button>
            <Button size="sm" variant="ghost" className="h-7 px-2 text-xs" onClick={() => setAsking(false)}>
              Cancel
            </Button>
          </span>
        ) : (
          <Button
            size="sm"
            variant="ghost"
            className="h-7 self-start px-2 text-xs"
            title="Forgets the values seen in every table; later analyses fill the lists again"
            onClick={() => setAsking(true)}
          >
            Forget…
          </Button>
        ))}
    </section>
  );
}
