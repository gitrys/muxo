import { useState } from "react";
import { ChevronDown, TriangleAlert } from "lucide-react";
import type { LibraryFile_Serialize } from "@/bindings";
import { CHIP, CHIP_OFF, CHIP_ON, OriginalLanguagePicker } from "@/components/original-language-picker";
import { TmdbSection } from "@/components/tmdb-match";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import type { useTmdb } from "@/hooks/use-tmdb";
import { choicesForFile, choicesForFiles, languageSource, sharedSetting } from "@/lib/original-language";
import { cn } from "@/lib/utils";

type Tmdb = ReturnType<typeof useTmdb>;

/** Sets the language by hand; resolves to an error message, or null on success. */
type SetLanguage = (language: string | null) => Promise<string | null>;

// Style guide "Info-Chip", clickable.
const LANGUAGE_CHIP =
  "inline-flex h-6 shrink-0 items-center gap-1 rounded-pill border bg-card px-2.5 text-2xs font-medium text-foreground/80 hover:bg-accent focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring";

/**
 * The original language of the open file in the details (D40), as in the old app: a chip with the
 * code and, beside it, where it comes from. The chip opens the dialog to change it.
 */
export function OriginalLanguageRow({ file, onOpen }: { file: LibraryFile_Serialize; onOpen: () => void }) {
  const { code, source, uncertain } = languageSource(file);
  return (
    <div className="flex min-w-0 items-center gap-2 border-b px-4 py-2 text-xs">
      <button
        type="button"
        onClick={onOpen}
        title="Original language (from TMDB or set by you): decides which tracks are kept. Click to change."
        className={LANGUAGE_CHIP}
      >
        Original language: <span className="font-semibold uppercase">{code ?? "—"}</span>
        <ChevronDown className="h-3 w-3 text-muted-foreground" aria-hidden />
      </button>
      <span
        className={cn("flex min-w-0 items-center gap-1 select-text", uncertain ? "text-warning" : "text-muted-foreground")}
      >
        {uncertain && <TriangleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />}
        <span className="truncate" title={source}>
          {source}
        </span>
        {uncertain && <span className="sr-only">(uncertain match)</span>}
      </span>
    </div>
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
      onSetFile: (paths: string[], language: string | null) => Promise<string | null>;
      onSetSeries: (seriesKey: string, language: string | null) => Promise<string | null>;
      onOpenTmdbSettings: () => void;
    }
  | { kind: "files"; files: LibraryFile_Serialize[]; onSet: SetLanguage };

/**
 * Changing the original language (D40), after the old app's dialog: pick it directly (for an
 * episode for the file or its whole series), or, for one file, choose the TMDB match it comes
 * from. A choice that works closes the dialog; an error stays in it.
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
  // Closes once the backend took the choice; a message keeps the dialog open to show it.
  const closingAfter =
    <A extends unknown[]>(set: (...args: A) => Promise<string | null>) =>
    async (...args: A): Promise<string | null> => {
      const message = await set(...args);
      if (message === null) close();
      return message;
    };

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="w-[56rem]">
        <div className="flex flex-col gap-1.5 border-b px-5 pt-4 pr-12 pb-3">
          <DialogTitle>Original language</DialogTitle>
          <DialogDescription className="truncate">
            {target.kind === "file"
              ? target.file.series
                ? `${target.file.name} · episode of “${target.file.series.name}”`
                : target.file.name
              : `Applies to all ${target.files.length} selected files`}
          </DialogDescription>
        </div>
        <div className="flex min-h-0 flex-col gap-5 overflow-y-auto px-5 py-4">
          {target.kind === "file" ? (
            <>
              <PickForFile
                file={target.file}
                onSetFile={closingAfter(target.onSetFile)}
                onSetSeries={closingAfter(target.onSetSeries)}
              />
              <TmdbSection
                // A new file starts a new search.
                key={target.file.path}
                file={target.file}
                tmdb={target.tmdb}
                onOpenSettings={() => {
                  close();
                  target.onOpenTmdbSettings();
                }}
                onDone={close}
              />
            </>
          ) : (
            <section aria-labelledby="pick-directly-title" className="flex flex-col gap-2">
              <PickTitle />
              <OriginalLanguagePicker
                label={`Original language of ${target.files.length} files`}
                choices={choicesForFiles(target.files)}
                current={sharedSetting(target.files)}
                onSet={closingAfter(target.onSet)}
              />
            </section>
          )}
        </div>
      </DialogContent>
    </Dialog>
  );
}

function PickTitle() {
  return (
    <h3 id="pick-directly-title" className="text-2xs font-semibold tracking-wider text-muted-foreground uppercase">
      Pick directly
    </h3>
  );
}

/** By hand for one file, or for its whole series when it is an episode. */
function PickForFile({
  file,
  onSetFile,
  onSetSeries,
}: {
  file: LibraryFile_Serialize;
  onSetFile: (paths: string[], language: string | null) => Promise<string | null>;
  onSetSeries: (seriesKey: string, language: string | null) => Promise<string | null>;
}) {
  const series = file.series;
  // Starts where the value that applies is set: the series, unless the file has its own.
  const [scope, setScope] = useState<"file" | "series">(
    series && file.originalLanguage === null && file.seriesLanguage !== null ? "series" : "file",
  );
  const forSeries = series !== null && scope === "series";
  return (
    <section aria-labelledby="pick-directly-title" className="flex flex-col gap-2">
      <div className="flex flex-wrap items-center gap-2">
        <PickTitle />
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
      </div>
      <OriginalLanguagePicker
        label={forSeries ? `Original language of the series ${series.name}` : `Original language of ${file.name}`}
        choices={choicesForFile(file)}
        current={forSeries ? file.seriesLanguage : file.originalLanguage}
        onSet={(language) => (forSeries ? onSetSeries(series.key, language) : onSetFile([file.path], language))}
      />
      {forSeries && file.originalLanguage !== null && (
        <p className="text-xs text-muted-foreground">
          This file has its own setting ({file.originalLanguage}), which wins over the series.
        </p>
      )}
    </section>
  );
}
