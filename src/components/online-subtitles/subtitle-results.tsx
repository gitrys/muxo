import type { MouseEvent } from "react";
import { Download, ListPlus, Loader2, Plus } from "lucide-react";
import type { SubdlLanguageGroup_Serialize as SubdlGroup, SubdlSubtitle_Serialize as SubdlSubtitle, TakeMode } from "@/bindings";
import { CodeBadge } from "@/components/original-language-picker";
import { Button } from "@/components/ui/button";
import type { DownloadPhase } from "@/hooks/use-subdl-downloads";
import { blockedProps } from "@/lib/blocked";
import { coverText, episodeLabel, hintSourceText, namesOf, sourceName, type ResultColumns } from "@/lib/subdl";
import { cn } from "@/lib/utils";

/**
 * The results of the "Online subtitles" tab as a table (D73), built like the old app's and the
 * track table: grid rows, a sticky head, a row per language group, the language as code badge.
 */

/** A flag SubDL itself set ("HI"): filled. */
export const SET_FLAG_PILL = "inline-flex items-center rounded-pill bg-warning/15 px-1.5 text-2xs font-medium text-warning";
/** A flag Muxo only guesses ("Forced?"): outlined, with a question mark (style guide, "Vorschlags-Pill"). */
export const GUESSED_FLAG_PILL =
  "inline-flex items-center rounded-pill border border-warning/50 px-1.5 text-2xs font-medium text-warning";
/** "Same release" (style guide, "Fit-Pill"): outlined, so it does not read as a warning. */
export const FIT_PILL =
  "inline-flex items-center rounded-pill border border-success/50 px-1.5 text-2xs font-medium text-success";
/** The row the details show: Muxo's selected row plus a slim blue bar on the left (row is `relative`). */
const ROW_SHOWN_IN_DETAILS =
  "bg-primary/10 hover:bg-primary/15 before:absolute before:inset-y-1.5 before:left-0 before:w-[3px] before:rounded-full before:bg-primary before:content-['']";

const HEAD =
  "sticky top-0 z-10 grid h-8 items-center gap-x-3 border-b bg-card px-4 text-2xs font-semibold tracking-wider text-muted-foreground uppercase";

/** Column tracks: [Fit] | Lang | Release | Flags | [Episode] | [FPS] | [Note] | [Source] | Author | [Actions]. */
function gridTemplate(columns: ResultColumns): string {
  return [
    columns.fit ? "6.5rem" : null,
    "3.5rem",
    "minmax(0,1fr)",
    "5.5rem",
    columns.episode ? "8rem" : null,
    columns.fps ? "4rem" : null,
    columns.note ? "minmax(0,0.6fr)" : null,
    columns.source ? "6.5rem" : null,
    "8rem",
    columns.actions ? "8.5rem" : null,
  ]
    .filter(Boolean)
    .join(" ");
}

/**
 * HI and Forced from the service (filled), Forced / HI guessed (outlined), "No HI" when a hint says
 * so, "MT" for a machine translation (OpenSubtitles, D187), else "—".
 */
export function SubtitleFlags({ subtitle }: { subtitle: SubdlSubtitle }) {
  const { hints, source } = subtitle;
  const service = sourceName(source);
  const pills: { label: string; className: string; title: string }[] = [];
  if (hints.noHi === null) {
    if (subtitle.hearingImpaired) {
      pills.push({ label: "HI", className: SET_FLAG_PILL, title: `${service} marks it for the hearing impaired` });
    } else if (hints.hearingImpaired !== null) {
      pills.push({
        label: "HI?",
        className: GUESSED_FLAG_PILL,
        title: `Guessed from ${hintSourceText(hints.hearingImpaired, source)}`,
      });
    }
  }
  if (subtitle.foreignPartsOnly) {
    pills.push({ label: "Forced", className: SET_FLAG_PILL, title: `${service} marks it as forced (foreign parts only)` });
  } else if (hints.forced !== null) {
    pills.push({ label: "Forced?", className: GUESSED_FLAG_PILL, title: `Guessed from ${hintSourceText(hints.forced, source)}` });
  }
  if (hints.noHi !== null) {
    pills.push({
      label: "No HI",
      className: "text-2xs text-muted-foreground",
      title: `Without HI, says ${hintSourceText(hints.noHi, source)}`,
    });
  }
  if (subtitle.machineTranslated) {
    pills.push({
      label: "MT",
      className: "text-2xs text-muted-foreground",
      title: `${service} says a machine or an AI translated it`,
    });
  }
  if (pills.length === 0) {
    return (
      <span className="text-muted-foreground" aria-label="No flags">
        —
      </span>
    );
  }
  return (
    <span className="flex flex-wrap items-center gap-1">
      {pills.map((p) => (
        <span key={p.label} className={p.className} title={p.title}>
          {p.label}
        </span>
      ))}
    </span>
  );
}

/** Downloading / Added / Saved / Pick file / Failed in the row. */
function RowDownloadState({ phase }: { phase: DownloadPhase }) {
  switch (phase.kind) {
    case "idle":
      return null;
    case "working":
      return phase.progress ? (
        <span className="mr-1 flex items-center gap-1 text-2xs tabular-nums text-muted-foreground">
          <Loader2 className="h-4 w-4 animate-spin text-primary" aria-hidden />
          {phase.progress.done}/{phase.progress.total}
        </span>
      ) : (
        <Loader2 className="mr-1 h-4 w-4 animate-spin text-primary" aria-label="Downloading" />
      );
    case "packed":
      return (
        <span
          className={cn(
            "mr-1 rounded-pill px-1.5 text-2xs font-medium",
            phase.added === phase.total ? "bg-success/15 text-success" : "bg-warning/15 text-warning",
          )}
          title={`Added ${phase.added} of ${phase.total} subtitles`}
        >
          Added {phase.added}
        </span>
      );
    case "done":
      return (
        <span
          className="mr-1 rounded-pill bg-success/15 px-1.5 text-2xs font-medium text-success"
          title={phase.saved.path ?? phase.saved.fileName}
        >
          {phase.mode === "addToFile" ? "Added" : "Exported"}
        </span>
      );
    case "choose":
      return (
        <span
          className="mr-1 rounded-pill bg-warning/15 px-1.5 text-2xs font-medium text-warning"
          title="The archive holds several subtitles: choose one in the details"
        >
          Pick file
        </span>
      );
    case "error":
      return (
        <span className="mr-1 rounded-pill bg-destructive/10 px-1.5 text-2xs font-medium text-destructive" title={phase.message}>
          Failed
        </span>
      );
  }
}

function SubtitleRow({
  subtitle,
  columns,
  selected,
  onSelect,
  phase,
  blocked,
  onDownload,
}: {
  subtitle: SubdlSubtitle;
  columns: ResultColumns;
  selected: boolean;
  onSelect: (url: string) => void;
  phase: DownloadPhase;
  /** Why the row buttons are off, or `null` each. */
  blocked: { add: string | null; export: string | null };
  onDownload: (subtitle: SubdlSubtitle, mode: TakeMode) => void;
}) {
  const working = phase.kind === "working";
  // A pack in a search for a season goes to its listed episodes through the dialog (D169 addendum).
  const pack = columns.listed && subtitle.covers.length > 1 ? subtitle.covers.length : null;
  const download = (mode: TakeMode) => (event: MouseEvent) => {
    // The buttons do their own thing; the row's click only selects.
    event.stopPropagation();
    // A blocked button stays reachable to say why (G5) and does nothing.
    if ((mode === "saveOnly" ? blocked.export : blocked.add) !== null) return;
    onDownload(subtitle, mode);
  };
  const addLabel = pack === null ? "Add to file" : `Add to ${pack} episodes…`;
  const exportOff = blockedProps(
    blocked.export,
    "Export…",
    "Download and save the subtitle file where you choose",
    "ghost",
  );
  const addOff = blockedProps(
    blocked.add,
    addLabel,
    pack === null
      ? "Download, save and add it as a subtitle track"
      : `Download it once and choose which of its subtitles goes to which of the ${pack} episodes`,
    "outline",
  );
  return (
    <div
      role="row"
      aria-selected={selected}
      onClick={() => onSelect(subtitle.url)}
      className={cn(
        "relative grid h-12 cursor-default items-center gap-x-3 border-b px-4 text-sm",
        selected ? ROW_SHOWN_IN_DETAILS : "hover:bg-accent/50",
      )}
      style={{ gridTemplateColumns: gridTemplate(columns) }}
    >
      {columns.fit && (
        <span role="cell">
          {subtitle.fits && (
            <span
              className={FIT_PILL}
              title={columns.listed ? "The release name is the name of a listed episode" : "The release name is the name of your file"}
            >
              Same release
            </span>
          )}
        </span>
      )}
      <span role="cell" title={subtitle.languageName ?? undefined}>
        <CodeBadge code={subtitle.language ?? "–"} />
      </span>
      <span role="cell" className="min-w-0">
        <button
          type="button"
          onClick={(event) => {
            event.stopPropagation();
            onSelect(subtitle.url);
          }}
          aria-pressed={selected}
          title={subtitle.releaseName || subtitle.archiveName}
          className="block w-full truncate rounded-sm text-left font-medium focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring"
        >
          {subtitle.releaseName || subtitle.archiveName || "—"}
        </button>
      </span>
      <span role="cell">
        <SubtitleFlags subtitle={subtitle} />
      </span>
      {columns.episode && (
        <span role="cell" className="flex min-w-0 flex-col text-xs tabular-nums text-muted-foreground">
          <span className="truncate">{episodeLabel(subtitle) ?? "—"}</span>
          {/* A search for a season: how many of the listed episodes it is for (D169). */}
          {columns.listed && (
            <span
              className={cn("truncate text-2xs", subtitle.covers.length > 0 && "text-foreground/80")}
              title={
                subtitle.covers.length === 0
                  ? "For none of the listed episodes"
                  : `For ${subtitle.covers.length} of the listed episodes`
              }
            >
              {coverText(subtitle)}
            </span>
          )}
        </span>
      )}
      {columns.fps && (
        <span role="cell" className="text-xs tabular-nums text-muted-foreground">
          {subtitle.fps ?? "—"}
        </span>
      )}
      {columns.note && (
        <span role="cell" className="truncate text-xs text-muted-foreground" title={subtitle.comment ?? undefined}>
          {subtitle.comment ?? ""}
        </span>
      )}
      {columns.source && (
        <span role="cell" className="truncate text-xs text-muted-foreground">
          {sourceName(subtitle.source)}
        </span>
      )}
      <span role="cell" className="truncate text-xs text-muted-foreground" title={subtitle.author ?? undefined}>
        {subtitle.author ?? "—"}
      </span>
      {columns.actions && (
        <span role="cell" className="flex items-center justify-end gap-0.5">
          <RowDownloadState phase={phase} />
          {!working && (
            <>
              <Button
                type="button"
                variant="ghost"
                size="icon-sm"
                {...exportOff}
                aria-label={exportOff["aria-label"] ?? "Export…"}
                onClick={download("saveOnly")}
                className={cn("text-muted-foreground", exportOff.className)}
              >
                <Download className="h-4 w-4" aria-hidden />
              </Button>
              <Button
                type="button"
                variant="outline"
                size="icon-sm"
                {...addOff}
                aria-label={addOff["aria-label"] ?? addLabel}
                onClick={download("addToFile")}
              >
                <Plus className="h-4 w-4" aria-hidden />
              </Button>
            </>
          )}
        </span>
      )}
    </div>
  );
}

/** "Add to episodes…" in a language's heading (D169 addendum); blocked with its reason (§7). */
function AddToEpisodesButton({ language, why, onRun }: { language: string; why: string | null; onRun: () => void }) {
  const { className, ...blocked } = blockedProps(
    why,
    "Add to episodes…",
    `Choose the best ${language} subtitle for each listed episode, then add them`,
    "outline",
  );
  return (
    <Button
      type="button"
      size="sm"
      variant="outline"
      {...blocked}
      className={cn("ml-auto h-6 px-2 text-2xs", className)}
      onClick={() => why === null && onRun()}
    >
      <ListPlus className="h-3.5 w-3.5" aria-hidden />
      Add to episodes…
    </Button>
  );
}

/**
 * The results grouped by language. `columns` come from all results, so a filter moves no column;
 * `groups` are the ones the filter keeps.
 */
export function SubtitleResults({
  groups,
  columns,
  selectedUrl,
  onSelect,
  phaseOf,
  blockedOf,
  onDownload,
  groupAction = null,
}: {
  groups: readonly SubdlGroup[];
  columns: ResultColumns;
  selectedUrl: string | null;
  onSelect: (url: string) => void;
  phaseOf: (url: string) => DownloadPhase;
  /** Why the buttons of a row are off, or `null` each (`actionsBlocked`). */
  blockedOf: (subtitle: SubdlSubtitle) => { add: string | null; export: string | null };
  onDownload: (subtitle: SubdlSubtitle, mode: TakeMode) => void;
  /** A search for a season: "Add to episodes…" in each language's heading, the best result per
   * episode (D169 addendum); `blockedOf` says why it cannot start. */
  groupAction?: { blockedOf: (group: SubdlGroup) => string | null; onRun: (group: SubdlGroup) => void } | null;
}) {
  const template = gridTemplate(columns);
  // One service, or several in one list (D190, D196).
  const service = columns.source
    ? namesOf(groups.flatMap((g) => g.subtitles.map((s) => s.source)))
    : sourceName(groups[0]?.subtitles[0]?.source ?? "subdl");
  return (
    <div role="table" aria-label={`${service} results`}>
      <div role="row" className={HEAD} style={{ gridTemplateColumns: template }}>
        {columns.fit && (
          <span role="columnheader" title="Whether the subtitle was made for your file's release">
            Fit
          </span>
        )}
        <span role="columnheader">Lang</span>
        <span role="columnheader">Release</span>
        <span role="columnheader">Flags</span>
        {columns.episode && <span role="columnheader">Episode</span>}
        {columns.fps && <span role="columnheader">FPS</span>}
        {columns.note && <span role="columnheader">Note</span>}
        {columns.source && <span role="columnheader">Source</span>}
        <span role="columnheader">Author</span>
        {columns.actions && (
          <span role="columnheader" className="sr-only">
            Actions
          </span>
        )}
      </div>
      {groups.map((group) => (
        <div key={group.code || "none"} role="rowgroup" aria-label={group.name}>
          <div className="flex items-center gap-2 border-b bg-muted/40 px-4 py-1.5">
            <span className="text-2xs font-semibold tracking-wider text-muted-foreground uppercase">{group.name}</span>
            <span className="text-2xs tabular-nums text-muted-foreground">{group.subtitles.length}</span>
            {groupAction !== null && (
              <AddToEpisodesButton
                language={group.name}
                why={groupAction.blockedOf(group)}
                onRun={() => groupAction.onRun(group)}
              />
            )}
          </div>
          {group.subtitles.map((subtitle) => (
            <SubtitleRow
              key={subtitle.url}
              subtitle={subtitle}
              columns={columns}
              selected={subtitle.url === selectedUrl}
              onSelect={onSelect}
              phase={phaseOf(subtitle.url)}
              blocked={blockedOf(subtitle)}
              onDownload={onDownload}
            />
          ))}
        </div>
      ))}
    </div>
  );
}
