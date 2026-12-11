/**
 * "Blocked with a reason" (style guide §7, D28 addendum): a button that cannot act now looks off
 * but keeps the pointer and the focus, so its tooltip says why. `disabled` would not do: `Button`
 * has `disabled:pointer-events-none`, and the tooltip never showed. The caller still ignores the
 * click (and a form its submit) while `why` is set.
 */

/** The `Button` variants a blocked button is drawn in; each keeps its look when hovered. */
export type BlockedVariant = "default" | "outline" | "ghost";

const LOOK = "cursor-default opacity-50";
const STILL_HOVER: Record<BlockedVariant, string> = {
  default: "hover:bg-primary",
  outline: "hover:bg-background hover:text-foreground dark:hover:bg-input/30",
  ghost: "hover:bg-transparent hover:text-inherit dark:hover:bg-transparent",
};

export type BlockedProps = {
  "aria-disabled": true | undefined;
  title: string | undefined;
  "aria-label": string | undefined;
  className: string | undefined;
};

/**
 * The props of a button `label` that is blocked while `why` is set (its tooltip and accessible
 * name say why); else its usual tooltip `idle`.
 */
export function blockedProps(
  why: string | null,
  label: string,
  idle: string | undefined,
  variant: BlockedVariant,
): BlockedProps {
  if (why === null) return { "aria-disabled": undefined, title: idle, "aria-label": undefined, className: undefined };
  return {
    "aria-disabled": true,
    title: why,
    "aria-label": `${label}: not possible. ${why}`,
    className: `${LOOK} ${STILL_HOVER[variant]}`,
  };
}
