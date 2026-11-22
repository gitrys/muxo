import { useState, type ClipboardEvent, type FormEvent } from "react";
import { X } from "lucide-react";
import { Button } from "@/components/ui/button";
import { addWords, removeAt } from "@/lib/rule-draft";
import { FIELD } from "./settings-form";

/**
 * A list of words or codes as removable chips, with a field to add more (style guide
 * "Regel-Editor"). Several entries can be typed or pasted at once, separated by commas
 * ("sdh, cc, hearing impaired" gives three chips); a paste with a comma adds them right away.
 * Duplicates (ignoring case) are skipped.
 */
export function ChipList({
  values,
  label,
  placeholder,
  emptyText,
  disabled,
  onChange,
}: {
  values: string[];
  /** Names the list for screen readers, e.g. "SDH keywords". */
  label: string;
  placeholder: string;
  /** Shown while the list is empty. */
  emptyText: string;
  disabled: boolean;
  onChange: (values: string[]) => void;
}) {
  const [typed, setTyped] = useState("");

  const add = (event: FormEvent) => {
    event.preventDefault();
    onChange(addWords(values, typed));
    setTyped("");
  };

  const paste = (event: ClipboardEvent<HTMLInputElement>) => {
    const text = event.clipboardData.getData("text");
    if (!text.includes(",")) return;
    event.preventDefault();
    onChange(addWords(values, `${typed},${text}`));
    setTyped("");
  };

  return (
    <div className="flex flex-wrap items-center gap-1.5">
      {values.length === 0 && <span className="text-xs text-muted-foreground">{emptyText}</span>}
      {values.map((value, index) => (
        <span
          key={value}
          className="inline-flex h-7 items-center gap-1 rounded-md border bg-background pl-2 pr-0.5 text-xs"
        >
          {value}
          <Button
            size="icon"
            variant="ghost"
            className="size-6"
            aria-label={`Remove ${value} from ${label}`}
            disabled={disabled}
            onClick={() => onChange(removeAt(values, index))}
          >
            <X aria-hidden />
          </Button>
        </span>
      ))}
      <form onSubmit={add} className="flex items-center gap-1">
        <input
          type="text"
          aria-label={`Add to ${label}, several separated by commas`}
          placeholder={placeholder}
          className={`${FIELD} w-36`}
          disabled={disabled}
          value={typed}
          onChange={(event) => setTyped(event.target.value)}
          onPaste={paste}
        />
        <Button
          type="submit"
          size="sm"
          variant="outline"
          className="h-7 px-2 text-xs"
          disabled={disabled || typed.trim() === ""}
        >
          Add
        </Button>
      </form>
    </div>
  );
}
