import { useState } from "react";
import { ChevronDown, CircleAlert, CircleCheck, Film, Files, TriangleAlert } from "lucide-react";
import type { LibraryFile_Serialize } from "@/bindings";
import { CHIP, CHIP_OFF, CHIP_ON, CodeBadge, LanguagePills, useLanguageNames } from "@/components/original-language-picker";
import { TmdbPreview, TmdbResults, useTmdbSearch } from "@/components/tmdb-match";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import type { useTmdb } from "@/hooks/use-tmdb";
import { languageLabel } from "@/lib/language-dialog";
import { languageSource, sharedSetting } from "@/lib/original-language";
import { cn } from "@/lib/utils";

type Tmdb = ReturnType<typeof useTmdb>;

/** Sets the language by hand; resolves to an error message, or null on success. */
type SetLanguage = (language: string | null) => Promise<string | null>;

// Style guide "Info-Chip"; the clickable one has a border, hover and focus.
export const INFO_CHIP =
  "inline-flex h-6 shrink-0 items-center gap-1 rounded-pill bg-muted px-2.5 text-2xs font-medium text-foreground/80 tabular-nums";
const LANGUAGE_CHIP = cn(
  INFO_CHIP,
  "border bg-card hover:bg-accent focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring",
);

/**
 * The original language of the open file in its details heading (D40, D49), as in the old app: a
 * chip with the code that opens the dialog. Where it comes from follows the other chips.
 */
export function OriginalLanguageChip({
  file,
  onOpen,
  locked = false,
}: {
  file: LibraryFile_Serialize;
  onOpen: () => void;
  /** A file it applies to waits for or is in a remux; the backend refuses the change then (D27). */
  locked?: boolean;
}) {
  const { code } = languageSource(file);
  return (
    <button
      type="button"
      // Locked, it stays reachable so its tooltip says why (style guide §7, G5).
      onClick={() => {
        if (!locked) onOpen();
      }}
      aria-disabled={locked || undefined}
      title={
        locked
          ? "Original language: locked while a remux, Quick-Edit or audio merge waits or runs. Change it after that."
          : "Original language (from TMDB or set by you): decides which tracks are kept. Click to change."
      }
      className={cn(LANGUAGE_CHIP, "aria-disabled:cursor-default aria-disabled:opacity-50 aria-disabled:hover:bg-card")}
    >
      Original language: <span className="font-semibold uppercase">{code ?? "—"}</span>
      <ChevronDown className="h-3 w-3 text-muted-foreground" aria-hidden />
    </button>
  );
}

/**
 * Where the open file's original language comes from; warns about an uncertain TMDB match and
 * offers to confirm it (`onConfirm`, D185).
 */
export function OriginalLanguageSource({ file, onConfirm }: { file: LibraryFile_Serialize; onConfirm?: () => void }) {
  const { source, uncertain } = languageSource(file);
  return (
    <span
      className={cn(
        "flex min-w-0 items-center gap-1 text-xs select-text",
        uncertain ? "text-warning" : "text-muted-foreground",
      )}
    >
      {uncertain && <TriangleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />}
      <span className="truncate" title={source}>
        {source}
      </span>
      {uncertain && <span className="sr-only">(uncertain match)</span>}
      {uncertain && onConfirm && (
        <Button
          size="sm"
          variant="ghost"
          className="h-6 shrink-0 px-1.5 text-xs text-foreground"
          title="The match is right: keep it and remove the warning"
          onClick={onConfirm}
        >
          <CircleCheck aria-hidden />
          Confirm
        </Button>
      )}
    </span>
  );
}

/** The chip for several selected files: their shared setting, "mixed" or "automatic". */
export function SelectionLanguageChip({ files, onOpen }: { files: LibraryFile_Serialize[]; onOpen: () => void }) {
  const shared = sharedSetting(files);
  return (
    <button type="button" onClick={onOpen} className={cn(LANGUAGE_CHIP, "self-start")}>
      Original language of {files.length} files:{" "}
      <span className={cn("font-semibold", shared ? "uppercase" : undefined)}>
        {shared === undefined ? "mixed" : shared === null ? "automatic" : shared}
      </span>
      <ChevronDown className="h-3 w-3 text-muted-foreground" aria-hidden />
    </button>
  );
}

type Target =
  | {
      kind: "file";
      file: LibraryFile_Serialize;
      tmdb: Tmdb;
      /** The original languages of the profiles, the quick choices (D48). */
      quickLanguages: string[];
      onSetFile: (paths: string[], language: string | null) => Promise<string | null>;
      onSetSeries: (seriesKey: string, language: string | null) => Promise<string | null>;
      onOpenTmdbSettings: () => void;
    }
  | { kind: "files"; files: LibraryFile_Serialize[]; quickLanguages: string[]; onSet: SetLanguage };

/**
 * Changing the original language (D40, D48), after the old app's dialog: the file and what
 * applies now on top (with "Undo" for a language set by hand), then the language picked directly
 * from the profiles' languages, or, for one file, the TMDB match it comes from with a poster on
 * the right. For one file the dialog has its full size from the start, so nothing grows when the
 * results come. A choice that works closes it; an error stays in it.
 */
export function OriginalLanguageDialog({
  open,
  onOpenChange,
  target,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  target: Target;
}) {
  const close = () => onOpenChange(false);
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className={target.kind === "file" ? "h-[42rem] w-[60rem]" : "w-[40rem]"}>
        {target.kind === "file" ? (
          <FileLanguage target={target} close={close} />
        ) : (
          <FilesLanguage target={target} close={close} />
        )}
      </DialogContent>
    </Dialog>
  );
}

/** Closes once the backend took the choice; a message keeps the dialog open to show it. */
function closingAfter(set: Promise<string | null>, close: () => void): Promise<string | null> {
  return set.then((message) => {
    if (message === null) close();
    return message;
  });
}

function FileLanguage({ target, close }: { target: Extract<Target, { kind: "file" }>; close: () => void }) {
  const { file } = target;
  const series = file.series;
  // Starts where the value that applies is set: the series, unless the file has its own.
  const [scope, setScope] = useState<"file" | "series">(
    series && file.originalLanguage === null && file.seriesLanguage !== null ? "series" : "file",
  );
  const forSeries = series !== null && scope === "series";
  const languages = useLanguageNames();
  const search = useTmdbSearch(file, target.tmdb, close);
  const now = languageSource(file);
  const setByHand = forSeries ? file.seriesLanguage : file.originalLanguage;
  const [undoError, setUndoError] = useState<string | null>(null);
  const setLanguage = (language: string | null) =>
    forSeries ? target.onSetSeries(series.key, language) : target.onSetFile([file.path], language);
  const undo = async () => setUndoError(await setLanguage(null));

  return (
    <>
      <header className="flex flex-col gap-1.5 border-b px-5 pt-4 pr-12 pb-3">
        <div className="flex min-w-0 flex-wrap items-center gap-2">
          <DialogTitle>Original language</DialogTitle>
          <span className={cn(HEAD_CHIP, "max-w-[22rem]")} title={file.path}>
            <Film className="size-3.5 shrink-0 text-muted-foreground" aria-hidden />
            <span className="truncate">{file.name}</span>
          </span>
          {series && (
            <div role="group" aria-label="Set the original language for" className="flex gap-1">
              <button
                type="button"
                aria-pressed={!forSeries}
                onClick={() => setScope("file")}
                className={cn(CHIP, !forSeries ? CHIP_ON : CHIP_OFF)}
              >
                This file
              </button>
              <button
                type="button"
                aria-pressed={forSeries}
                onClick={() => setScope("series")}
                className={cn(CHIP, forSeries ? CHIP_ON : CHIP_OFF)}
              >
                Whole series “{series.name}”
              </button>
            </div>
          )}
          <NowChip
            code={now.code}
            source={now.source}
            names={languages.names}
            onUndo={setByHand !== null ? () => void undo() : null}
          />
        </div>
        <DialogDescription>
          Decides which audio and subtitle tracks are kept. Pick the language directly or find the{" "}
          {series ? "series" : "movie"} on TMDB.
        </DialogDescription>
        {forSeries && file.originalLanguage !== null && (
          <p className="text-xs text-muted-foreground">
            This file has its own setting ({file.originalLanguage}), which wins over the series.
          </p>
        )}
        {undoError && <ErrorLine text={undoError} />}
      </header>

      <div className="flex min-h-0 flex-1">
        <div className="flex min-h-0 min-w-0 flex-1 flex-col gap-3 px-5 py-4">
          <section aria-labelledby="pick-directly-title" className="flex flex-col gap-2">
            <PickTitle />
            <LanguagePills
              label={forSeries ? `Original language of the series ${series.name}` : `Original language of ${file.name}`}
              choices={target.quickLanguages}
              current={now.code}
              onSet={(language) => closingAfter(setLanguage(language), close)}
            />
          </section>
          <div className="flex items-center gap-3 text-xs text-muted-foreground" aria-hidden>
            <span className="flex-1 border-t" />
            or find the {series ? "series" : "movie"} on TMDB
            <span className="flex-1 border-t" />
          </div>
          <TmdbResults
            search={search}
            names={languages.names}
            onOpenSettings={() => {
              close();
              target.onOpenTmdbSettings();
            }}
          />
        </div>
        {/* Its place is there from the start (D48); in a narrow window the list alone remains. */}
        <aside aria-label="Preview" className="hidden w-64 shrink-0 flex-col gap-2 overflow-y-auto border-l px-4 py-4 lg:flex">
          <TmdbPreview search={search} names={languages.names} />
        </aside>
      </div>

      <footer className="flex justify-end border-t px-5 py-3">
        <Button size="sm" variant="outline" onClick={close}>
          Cancel
        </Button>
      </footer>
    </>
  );
}

/** Several selected files: what they share now and the language picked directly, without TMDB. */
function FilesLanguage({ target, close }: { target: Extract<Target, { kind: "files" }>; close: () => void }) {
  const { files } = target;
  const languages = useLanguageNames();
  const shared = sharedSetting(files);
  const anyByHand = files.some((file) => file.originalLanguage !== null);
  const [undoError, setUndoError] = useState<string | null>(null);

  return (
    <>
      <header className="flex flex-col gap-1.5 border-b px-5 pt-4 pr-12 pb-3">
        <div className="flex min-w-0 flex-wrap items-center gap-2">
          <DialogTitle>Original language</DialogTitle>
          <span className={HEAD_CHIP}>
            <Files className="size-3.5 shrink-0 text-muted-foreground" aria-hidden />
            {files.length} files
          </span>
          <NowChip
            code={shared ?? null}
            empty={shared === undefined ? "mixed" : "automatic"}
            source={shared ? "set by you" : null}
            names={languages.names}
            onUndo={anyByHand ? () => void target.onSet(null).then(setUndoError) : null}
          />
        </div>
        <DialogDescription>Decides which audio and subtitle tracks are kept, in all {files.length} files.</DialogDescription>
        {undoError && <ErrorLine text={undoError} />}
      </header>
      <section aria-labelledby="pick-directly-title" className="flex flex-col gap-2 px-5 py-4">
        <PickTitle />
        <LanguagePills
          label={`Original language of ${files.length} files`}
          choices={target.quickLanguages}
          current={shared ?? null}
          onSet={(language) => closingAfter(target.onSet(language), close)}
        />
      </section>
      <footer className="flex justify-end border-t px-5 py-3">
        <Button size="sm" variant="outline" onClick={close}>
          Cancel
        </Button>
      </footer>
    </>
  );
}

// The chips in the dialog's head (style guide "Info-Chip").
const HEAD_CHIP = "inline-flex h-6 shrink-0 items-center gap-1.5 rounded-pill border px-2.5 text-xs";

/**
 * What applies now and where it comes from; "Undo" while it is set by hand, which makes it
 * automatic again (D48, in place of the old "Automatic" chip).
 */
function NowChip({
  code,
  empty = "not known",
  source,
  names,
  onUndo,
}: {
  code: string | null;
  /** What stands without a language, e.g. "mixed" for several files. */
  empty?: string;
  /** Where it comes from; `null`: nothing to say. */
  source: string | null;
  names: ReadonlyMap<string, string>;
  onUndo: (() => void) | null;
}) {
  return (
    <span className={cn(HEAD_CHIP, "min-w-0")}>
      <span className="shrink-0">Now:</span>
      {code !== null && <CodeBadge code={code} />}
      <span className="shrink-0 font-medium">{code === null ? empty : languageLabel(names, code)}</span>
      {source !== null && (
        <span className="min-w-0 truncate text-muted-foreground" title={source}>
          · {source}
        </span>
      )}
      {onUndo && (
        <button
          type="button"
          onClick={onUndo}
          title="Back to automatic: TMDB or the Original flag in the file decides"
          className="shrink-0 rounded-sm font-medium text-primary hover:underline focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring"
        >
          Undo
        </button>
      )}
    </span>
  );
}

function ErrorLine({ text }: { text: string }) {
  return (
    <p role="alert" className="flex items-center gap-1.5 text-xs text-destructive">
      <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
      <span className="select-text">{text}</span>
    </p>
  );
}

function PickTitle() {
  return (
    <h3 id="pick-directly-title" className="text-2xs font-semibold tracking-wider text-muted-foreground uppercase">
      Pick directly
    </h3>
  );
}
