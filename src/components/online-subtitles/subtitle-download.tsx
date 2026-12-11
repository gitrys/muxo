import { Check, CircleAlert, Download, ExternalLink, Loader2, Plus } from "lucide-react";
import {
  type SubdlFile_Serialize as SubdlFile,
  type SubdlSubtitle_Serialize as SubdlSubtitle,
} from "@/bindings";
import { Button } from "@/components/ui/button";
import { blockedProps } from "@/lib/blocked";
import type { SubdlDownloads } from "@/hooks/use-subdl-downloads";
import { hintSourceText, savedText, sourceName } from "@/lib/subdl";
import { cn } from "@/lib/utils";

const SECTION_LABEL = "text-2xs font-semibold tracking-wider text-muted-foreground uppercase";

function sizeText(bytes: number | null): string {
  if (bytes === null) return "";
  return bytes < 1024 ? `${bytes} B` : `${Math.ceil(bytes / 1024)} KB`;
}

function Flag({
  label,
  checked,
  hint,
  disabled,
  onChange,
}: {
  label: string;
  checked: boolean;
  hint: string | null;
  disabled: boolean;
  onChange: (on: boolean) => void;
}) {
  return (
    <label className={cn("flex items-start gap-2 text-sm", disabled && "opacity-60")}>
      <input
        type="checkbox"
        className="mt-1 h-3.5 w-3.5 accent-primary"
        checked={checked}
        disabled={disabled}
        onChange={(e) => onChange(e.target.checked)}
      />
      <span className="flex flex-col">
        <span>{label}</span>
        {hint && <span className="text-xs text-muted-foreground">{hint}</span>}
      </span>
    </label>
  );
}

/**
 * Downloading the chosen result (D72): forced and HI (suggested by the hints), "Add to file" or
 * "Export…" (D96). The state lives in the tab (D73), so the row buttons share it. With several
 * subtitles in the archive and none fitting the file's episode the user picks one here.
 * `file`: the listed file it goes to (the searched file, or the episode of a season, D169);
 * `blocked`: why "Add" and "Export…" cannot start, or `null` each (`actionsBlocked`).
 * `pack`: in a search for a season, how many listed episodes a pack covers; "Add" then fetches it
 * and asks which subtitle goes to which episode (`onAddPack`, D169 addendum).
 * `sevenZip`: for a RAR or 7z file from Jimaku while 7-Zip is missing, the way to 7-Zip and to
 * the file's page on Jimaku (D198); `null` otherwise.
 */
export function SubtitleDownload({
  subtitle,
  file,
  blocked,
  pack,
  onAddPack,
  downloads,
  sevenZip = null,
}: {
  subtitle: SubdlSubtitle;
  file: SubdlFile | null;
  blocked: { add: string | null; export: string | null };
  pack: number | null;
  onAddPack: () => void;
  downloads: SubdlDownloads;
  sevenZip?: { onShow: () => void; onOpenPage: () => void } | null;
}) {
  const phase = downloads.phaseOf(subtitle.url);
  const flags = downloads.flagsOf(subtitle);
  const working = phase.kind === "working";
  const add = () => {
    if (blocked.add !== null) return;
    if (pack === null) void downloads.run(subtitle, "addToFile");
    else onAddPack();
  };
  // Blocked with the reason in the tooltip and the name (G5); while a download runs simply off.
  const addOff = blockedProps(
    blocked.add,
    pack === null ? "Add to file" : `Add to ${pack} episodes…`,
    pack !== null
      ? `Download it once and choose which of its subtitles goes to which of the ${pack} episodes`
      : file
        ? `Add it as a subtitle track of ${file.name}`
        : undefined,
    "default",
  );
  const exportOff = blockedProps(blocked.export, "Export…", "Save the subtitle file where you choose", "outline");
  const hints = subtitle.hints;

  return (
    <section aria-label="Download" className="flex flex-col gap-3 border-t px-5 py-3.5">
      <h3 className={SECTION_LABEL}>Download</h3>
      <div className="flex flex-col gap-2">
        <Flag
          label="Forced"
          checked={flags.forced}
          disabled={working}
          hint={
            subtitle.foreignPartsOnly
              ? `Marked by ${sourceName(subtitle.source)}`
              : hints.forced !== null
                ? `Suggested by ${hintSourceText(hints.forced, subtitle.source)}`
                : null
          }
          onChange={(forced) => downloads.setFlags(subtitle, { ...flags, forced })}
        />
        <Flag
          label="Hearing impaired (HI)"
          checked={flags.hearingImpaired}
          disabled={working}
          hint={
            hints.noHi !== null
              ? `Without HI, says ${hintSourceText(hints.noHi, subtitle.source)}`
              : subtitle.hearingImpaired
                ? `Marked by ${sourceName(subtitle.source)}`
                : hints.hearingImpaired !== null
                  ? `Suggested by ${hintSourceText(hints.hearingImpaired, subtitle.source)}`
                  : null
          }
          onChange={(hearingImpaired) => downloads.setFlags(subtitle, { ...flags, hearingImpaired })}
        />
        <p className="text-xs text-muted-foreground">
          {subtitle.source === "openSubtitles" || (subtitle.source === "jimaku" && !/\.(zip|rar|7z)$/i.test(subtitle.archiveName))
            ? "The file’s own name"
            : "The name of the file in the archive"}{" "}
          wins where it
          says forced or HI. “Add to file” keeps only Muxo’s
          working copy; “Export…” asks where to save the file.
        </p>
      </div>

      <div className="flex flex-wrap items-center gap-2">
        <Button
          size="sm"
          {...addOff}
          disabled={blocked.add === null && working}
          onClick={add}
        >
          {working && phase.mode === "addToFile" ? <Loader2 className="animate-spin" aria-hidden /> : <Plus aria-hidden />}
          {pack === null ? "Add to file" : `Add to ${pack} episodes…`}
        </Button>
        <Button
          size="sm"
          variant="outline"
          {...exportOff}
          disabled={blocked.export === null && working}
          onClick={() => {
            if (blocked.export === null) void downloads.run(subtitle, "saveOnly");
          }}
        >
          {working && phase.mode === "saveOnly" ? <Loader2 className="animate-spin" aria-hidden /> : <Download aria-hidden />}
          Export…
        </Button>
      </div>
      {(blocked.add ?? blocked.export) && <p className="text-xs text-muted-foreground">{blocked.add ?? blocked.export}.</p>}
      {sevenZip && (
        <div className="flex flex-wrap items-center gap-2">
          <Button size="sm" variant="outline" onClick={sevenZip.onShow}>
            Show 7-Zip
          </Button>
          <Button size="sm" variant="ghost" onClick={sevenZip.onOpenPage} title="Download it there and add it with “Add subtitle…”">
            <ExternalLink aria-hidden />
            Open on Jimaku
          </Button>
        </div>
      )}

      {phase.kind === "working" && phase.progress && (
        <div role="status" className="flex items-center gap-2 text-xs">
          <Loader2 className="h-3.5 w-3.5 shrink-0 animate-spin text-primary" aria-hidden />
          <span className="tabular-nums">
            Adding {phase.progress.done + 1} of {phase.progress.total}…
          </span>
          <Button
            size="sm"
            variant="ghost"
            className="ml-auto h-7 px-2 text-xs"
            title="Stop after the subtitle being added"
            onClick={() => downloads.stop(subtitle.url)}
          >
            Cancel
          </Button>
        </div>
      )}

      {phase.kind === "packed" && (
        <p role="status" className={cn("flex items-start gap-2 text-xs", phase.added === phase.total ? "text-success" : "text-warning")}>
          <Check className="mt-0.5 h-3.5 w-3.5 shrink-0" aria-hidden />
          <span>
            Added {phase.added} of {phase.total} subtitles to the episodes.
          </span>
        </p>
      )}

      {phase.kind === "choose" && file && (
        <div className="flex flex-col gap-1.5 rounded-md bg-muted/40 p-2.5">
          <p className="text-xs">The archive holds {phase.entries.length} subtitles. Choose one:</p>
          <ul className="flex flex-col gap-0.5">
            {phase.entries.map((entry) => (
              <li key={entry.name}>
                <button
                  type="button"
                  onClick={() => void downloads.take(subtitle, phase.mode, entry.name)}
                  title={entry.name}
                  className="flex w-full items-center gap-2 rounded-md px-2 py-1 text-left hover:bg-accent focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring"
                >
                  <span className="min-w-0 flex-1 truncate font-mono text-2xs">{entry.name}</span>
                  <span className="shrink-0 text-2xs tabular-nums text-muted-foreground">{sizeText(entry.size)}</span>
                </button>
              </li>
            ))}
          </ul>
          <Button size="sm" variant="ghost" className="h-7 self-start px-2 text-xs" onClick={() => downloads.cancel(subtitle)}>
            Cancel
          </Button>
        </div>
      )}

      {phase.kind === "done" && file && (
        <p role="status" className="flex items-start gap-2 text-xs text-success">
          <Check className="mt-0.5 h-3.5 w-3.5 shrink-0" aria-hidden />
          <span className="min-w-0 flex-1 select-text break-words">
            {savedText(phase.saved, phase.mode === "addToFile", file.name)}
          </span>
        </p>
      )}

      {phase.kind === "error" && (
        <div role="alert" className="flex items-start gap-2 text-xs text-destructive">
          <CircleAlert className="mt-0.5 h-3.5 w-3.5 shrink-0" aria-hidden />
          <span className="min-w-0 flex-1 select-text">{phase.message}</span>
          <Button
            size="sm"
            variant="outline"
            className="h-7 shrink-0 px-2 text-xs"
            disabled={(phase.mode === "addToFile" ? blocked.add : blocked.export) !== null}
            onClick={() => (phase.mode === "addToFile" ? add() : void downloads.run(subtitle, phase.mode))}
          >
            Try again
          </Button>
        </div>
      )}
    </section>
  );
}
