/** How many names a question lists before "and N more". */
const MAX_NAMES = 8;

/** The names a question is about, the first few and "and N more" (D117, D118). Each shows its
 *  `title` as tooltip, else its name. */
export function NameList({ names }: { names: { key: string; name: string; title?: string }[] }) {
  const shown = names.slice(0, MAX_NAMES);
  return (
    <ul className="flex flex-col gap-0.5 text-xs">
      {shown.map((n) => (
        <li key={n.key} className="truncate" title={n.title ?? n.name}>
          {n.name}
        </li>
      ))}
      {names.length > shown.length && <li className="text-muted-foreground">and {names.length - shown.length} more</li>}
    </ul>
  );
}
