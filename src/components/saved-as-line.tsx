import { useEffect, useState } from "react";
import { ChevronDown, CircleAlert } from "lucide-react";
import { commands, type LibraryFile_Serialize, type SavedAs } from "@/bindings";
import { cn } from "@/lib/utils";

/** How many answers `known` keeps; the oldest goes first. */
const KNOWN_MAX = 500;
/**
 * The last answer for each file and state, so details shown anew (back from Subtitles or Settings)
 * show the name at once. It is asked again all the same: a changed file name template has no part
 * in the key, and its answer replaces the old one a moment later.
 */
const known = new Map<string, SavedAs>();

function remember(key: string, savedAs: SavedAs) {
  known.delete(key);
  known.set(key, savedAs);
  for (const oldest of known.keys()) {
    if (known.size <= KNOWN_MAX) break;
    known.delete(oldest);
  }
}

/** Forgets the remembered answers; for tests. */
export function forgetSavedAs() {
  known.clear();
}

/**
 * The name a remux of `file` writes now, with why (D127): template, title source, " (2)" when the
 * name is taken. Asked again when the file's name, series, TMDB answers or remux change; after
 * Settings › File names the details are shown anew and ask again.
 */
export function SavedAsLine({ file }: { file: LibraryFile_Serialize }) {
  const key = JSON.stringify([file.path, file.name, file.series, file.tmdb, file.seriesTmdb, file.remuxed]);
  const [answer, setAnswer] = useState<{ key: string; savedAs: SavedAs } | null>(() => {
    const savedAs = known.get(key);
    return savedAs === undefined ? null : { key, savedAs };
  });
  const [error, setError] = useState<{ key: string; message: string } | null>(null);
  const [open, setOpen] = useState(false);

  useEffect(() => {
    let active = true;
    const path = (JSON.parse(key) as [string])[0];
    commands
      .savedAs(path)
      .then((result) => {
        if (!active) return;
        if (result.status === "ok") {
          remember(key, result.data);
          setAnswer({ key, savedAs: result.data });
          setError(null);
        } else {
          setError({ key, message: result.error.message });
        }
      })
      .catch((e: unknown) => {
        if (active) setError({ key, message: `The name could not be found: ${String(e)}` });
      });
    return () => {
      active = false;
    };
  }, [key]);

  if (error !== null && error.key === key) {
    return (
      <p role="alert" className="flex items-center gap-1.5 text-2xs text-destructive">
        <CircleAlert className="h-3 w-3 shrink-0" aria-hidden />
        {error.message}
      </p>
    );
  }
  // The last answer stays while a new one is asked, so the line does not jump. Before the first
  // one the line holds its place, so the tracks below do not move down when the name comes.
  if (answer === null) {
    return (
      <p className="flex min-w-0 items-center gap-1.5 text-2xs text-muted-foreground" aria-busy>
        <span className="shrink-0">Remux saves as</span>
        <span className="truncate">…</span>
        <span className="invisible inline-flex shrink-0 items-center gap-0.5 px-1" aria-hidden>
          Why
          <ChevronDown className="h-3 w-3" />
        </span>
      </p>
    );
  }
  const { savedAs } = answer;
  return (
    <div className="flex min-w-0 flex-col gap-1">
      <p className="flex min-w-0 items-center gap-1.5 text-2xs text-muted-foreground">
        <span className="shrink-0">Remux saves as</span>
        <span
          className={cn("truncate select-text", savedAs.renamed ? "font-medium text-foreground" : undefined)}
          title={savedAs.fileName}
        >
          {savedAs.fileName}
        </span>
        <button
          type="button"
          aria-expanded={open}
          aria-label="Why this name"
          onClick={() => setOpen((o) => !o)}
          className="inline-flex shrink-0 items-center gap-0.5 rounded-md px-1 outline-hidden hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50"
        >
          Why
          <ChevronDown className={cn("h-3 w-3 transition-transform", open && "rotate-180")} aria-hidden />
        </button>
      </p>
      {open && (
        <ul className="flex list-disc flex-col gap-0.5 pl-4 text-2xs text-muted-foreground select-text">
          {savedAs.reasons.map((reason) => (
            <li key={reason}>{reason}</li>
          ))}
        </ul>
      )}
    </div>
  );
}
