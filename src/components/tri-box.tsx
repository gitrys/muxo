import { useEffect, useRef } from "react";

/** A native checkbox in the style of the lists. */
export const CHECKBOX = "size-4 accent-primary disabled:cursor-not-allowed disabled:opacity-60";

/** A native checkbox that can show "some" (the column headers). */
export function TriBox({
  state,
  label,
  disabled,
  onChange,
}: {
  state: boolean | "indeterminate";
  label: string;
  disabled?: boolean;
  onChange: (on: boolean) => void;
}) {
  const ref = useRef<HTMLInputElement>(null);
  useEffect(() => {
    if (ref.current) ref.current.indeterminate = state === "indeterminate";
  }, [state]);
  return (
    <input
      ref={ref}
      type="checkbox"
      className={CHECKBOX}
      aria-label={label}
      title={label}
      checked={state === true}
      disabled={disabled}
      onChange={(e) => onChange(e.target.checked)}
    />
  );
}
