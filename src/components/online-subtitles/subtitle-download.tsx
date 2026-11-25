import { useEffect, useState } from "react";
import { CircleAlert, Download, FilePlus2, Loader2 } from "lucide-react";
import {
  commands,
  type ArchiveEntry,
  type SubdlFile_Serialize as SubdlFile,
  type SubdlSubtitle_Serialize as SubdlSubtitle,
  type SubtitleFolder,
  type TakeMode,
} from "@/bindings";
import { Button } from "@/components/ui/button";
import { messageOf, unwrap } from "@/lib/backend";
import { downloadBlocked, hintSourceText, initialFlags, savedText } from "@/lib/subdl";
import { showToast } from "@/lib/toasts";
import { cn } from "@/lib/utils";

type Phase =
  | { kind: "idle" }
  | { kind: "working"; mode: TakeMode }
  | { kind: "choose"; mode: TakeMode; entries: ArchiveEntry[] }
  | { kind: "error"; mode: TakeMode; message: string };

const FOLDER_TEXT: Record<SubtitleFolder, string> = {
  nextToVideo: "Saved next to the video, as set under Settings › Subtitle files.",
  subfolder: "Saved in “_subtitles” beside the video, as set under Settings › Subtitle files.",
};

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
    <label className={cn("flex items-start gap-2 text-xs", disabled && "opacity-60")}>
      <input
        type="checkbox"
        className="mt-0.5 h-3.5 w-3.5 accent-primary"
        checked={checked}
        disabled={disabled}
        onChange={(e) => onChange(e.target.checked)}
      />
      <span className="flex flex-col">
        <span className="font-medium">{label}</span>
        {hint && <span className="text-muted-foreground">{hint}</span>}
      </span>
    </label>
  );
}

/**
 * Downloading the chosen result (D72): forced and HI (suggested by the hints), "Add to file" or
 * "Save only". The archive is fetched first; with several subtitles in it and none fitting the
 * file's episode the user picks one. `file`: the listed file the search was for.
 */
export function SubtitleDownload({
  subtitle,
  file,
  hasKey,
  onDownloaded,
}: {
  subtitle: SubdlSubtitle;
  file: SubdlFile | null;
  hasKey: boolean;
  /** An archive came from SubDL (one of the daily downloads). */
  onDownloaded: () => void;
}) {
  const start = initialFlags(subtitle);
  const [forced, setForced] = useState(start.forced);
  const [hearingImpaired, setHearingImpaired] = useState(start.hearingImpaired);
  const [phase, setPhase] = useState<Phase>({ kind: "idle" });
  const [folder, setFolder] = useState<SubtitleFolder | null>(null);

  useEffect(() => {
    let current = true;
    commands
      .subtitleFolder()
      .then((result) => current && result.status === "ok" && setFolder(result.data))
      .catch(() => {});
    return () => {
      current = false;
    };
  }, []);

  const blocked = downloadBlocked(file, hasKey);
  const working = phase.kind === "working";

  const take = async (target: SubdlFile, mode: TakeMode, entry: string) => {
    setPhase({ kind: "working", mode });
    try {
      const saved = await unwrap(
        () =>
          commands.subdlTake({
            path: target.path,
            url: subtitle.url,
            entry,
            language: subtitle.language,
            forced,
            hearingImpaired,
            mode,
          }),
        "The subtitle could not be taken",
      );
      setPhase({ kind: "idle" });
      showToast(savedText(saved, mode === "addToFile", target.name), "info", {
        label: "Show in folder",
        run: () => {
          void commands.revealDownloadedSubtitle(saved.path).then((result) => {
            if (result.status === "error") showToast(result.error.message, "warning");
          });
        },
      });
    } catch (e: unknown) {
      setPhase({ kind: "error", mode, message: messageOf(e) });
    }
  };

  const run = async (mode: TakeMode) => {
    if (file === null) return;
    const target = file;
    setPhase({ kind: "working", mode });
    try {
      const downloaded = await unwrap(
        () => commands.subdlDownload(subtitle.url, target.path),
        "The subtitle could not be downloaded",
      );
      if (downloaded.downloaded) onDownloaded();
      if (downloaded.suggested !== null) await take(target, mode, downloaded.suggested);
      else setPhase({ kind: "choose", mode, entries: downloaded.entries });
    } catch (e: unknown) {
      setPhase({ kind: "error", mode, message: messageOf(e) });
    }
  };

  const hints = subtitle.hints;
  return (
    <section aria-label="Download" className="flex flex-col gap-2.5 border-t px-4 py-3">
      <h3 className="text-2xs font-semibold tracking-wider text-muted-foreground uppercase">Download</h3>
      <div className="flex flex-col gap-2">
        <Flag
          label="Forced"
          checked={forced}
          disabled={working}
          hint={hints.forced !== null ? `Suggested by ${hintSourceText(hints.forced)}` : null}
          onChange={setForced}
        />
        <Flag
          label="For the hearing impaired (HI)"
          checked={hearingImpaired}
          disabled={working}
          hint={
            hints.noHi !== null
              ? `Without HI, says ${hintSourceText(hints.noHi)}`
              : subtitle.hearingImpaired
                ? "Marked by SubDL"
                : hints.hearingImpaired !== null
                  ? `Suggested by ${hintSourceText(hints.hearingImpaired)}`
                  : null
          }
          onChange={setHearingImpaired}
        />
        <p className="text-xs text-muted-foreground">
          The name of the file in the archive wins where it says forced or HI.
          {folder && ` ${FOLDER_TEXT[folder]}`}
        </p>
      </div>

      <div className="flex flex-wrap items-center gap-2">
        <Button
          size="sm"
          disabled={blocked !== null || working}
          title={blocked ?? (file ? `Save it and add it as a subtitle track of ${file.name}` : undefined)}
          onClick={() => void run("addToFile")}
        >
          {working && phase.mode === "addToFile" ? <Loader2 className="animate-spin" aria-hidden /> : <FilePlus2 aria-hidden />}
          Add to file
        </Button>
        <Button
          size="sm"
          variant="outline"
          disabled={blocked !== null || working}
          title={blocked ?? "Only save the subtitle file"}
          onClick={() => void run("saveOnly")}
        >
          {working && phase.mode === "saveOnly" ? <Loader2 className="animate-spin" aria-hidden /> : <Download aria-hidden />}
          Save only
        </Button>
      </div>
      {blocked && <p className="text-xs text-muted-foreground">{blocked}.</p>}

      {phase.kind === "choose" && file && (
        <div className="flex flex-col gap-1.5 rounded-md bg-muted/40 p-2.5">
          <p className="text-xs">The archive holds {phase.entries.length} subtitles. Choose one:</p>
          <ul className="flex flex-col gap-0.5">
            {phase.entries.map((entry) => (
              <li key={entry.name}>
                <button
                  type="button"
                  onClick={() => void take(file, phase.mode, entry.name)}
                  title={entry.name}
                  className="flex w-full items-center gap-2 rounded-md px-2 py-1 text-left hover:bg-accent focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring"
                >
                  <span className="min-w-0 flex-1 truncate font-mono text-2xs">{entry.name}</span>
                  <span className="shrink-0 text-2xs tabular-nums text-muted-foreground">{sizeText(entry.size)}</span>
                </button>
              </li>
            ))}
          </ul>
          <Button size="sm" variant="ghost" className="h-7 self-start px-2 text-xs" onClick={() => setPhase({ kind: "idle" })}>
            Cancel
          </Button>
        </div>
      )}

      {phase.kind === "error" && (
        <div role="alert" className="flex items-start gap-2 text-xs text-destructive">
          <CircleAlert className="mt-0.5 h-3.5 w-3.5 shrink-0" aria-hidden />
          <span className="min-w-0 flex-1 select-text">{phase.message}</span>
          <Button
            size="sm"
            variant="outline"
            className="h-7 shrink-0 px-2 text-xs"
            disabled={blocked !== null}
            onClick={() => void run(phase.mode)}
          >
            Try again
          </Button>
        </div>
      )}
    </section>
  );
}
