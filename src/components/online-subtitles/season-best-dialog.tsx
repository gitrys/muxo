import { useMemo, useState } from "react";
import type {
  SubdlFile_Serialize as SubdlFile,
  SubdlLanguageGroup_Serialize as SubdlGroup,
  SubdlQuota,
  SubdlSubtitle_Serialize as SubdlSubtitle,
} from "@/bindings";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import { blockedProps } from "@/lib/blocked";
import type { Season } from "@/lib/season-subtitles";
import { downloadsText, episodeChoices, quotaBlocked } from "@/lib/subdl";
import { cn } from "@/lib/utils";

/** "Release · Same release · HI": what an option of an episode's results says about it. */
function optionText(subtitle: SubdlSubtitle, path: string): string {
  return [
    subtitle.releaseName || subtitle.archiveName || subtitle.url,
    subtitle.fitsPaths.includes(path) ? "Same release" : null,
    subtitle.suggested.hearingImpaired ? "HI" : null,
    subtitle.suggested.forced ? "Forced" : null,
  ]
    .filter(Boolean)
    .join(" · ");
}

/**
 * The best result of one language for each listed episode of a season (D169 addendum), laid out
 * like the season dialog of D60: a row per episode with its single results, best first, preset
 * where the rules want the language and the episode lacks it. Each chosen result is one download
 * of the service's daily quota, so the count stands next to what is left, and more than that is
 * blocked; without a known quota nothing is said about one (D225). `onAdd` gets the chosen results in episode order.
 */
export function SeasonBestDialog({
  season,
  group,
  files,
  service,
  downloads,
  onAdd,
  onCancel,
}: {
  season: Season;
  group: SubdlGroup;
  files: ReadonlyMap<string, SubdlFile>;
  /** Who the results come from, as the window names it. */
  service: string;
  /** The service's download quota; `null` when it gives none. */
  downloads: SubdlQuota | null;
  onAdd: (subtitles: SubdlSubtitle[]) => void;
  onCancel: () => void;
}) {
  const choices = useMemo(() => episodeChoices(season.episodes, files, group), [season, files, group]);
  const [chosen, setChosen] = useState<(string | null)[]>(() => choices.map((c) => c.chosen));
  const picked = choices.flatMap((choice, row) => choice.candidates.filter((s) => s.url === chosen[row]));
  const why = picked.length === 0 ? "Choose a subtitle for at least one episode" : quotaBlocked(picked.length, downloads);
  const { className, ...blocked } = blockedProps(
    why,
    "Add",
    "Download each chosen subtitle and add it to its episode",
    "default",
  );

  return (
    <Dialog open onOpenChange={(open) => !open && onCancel()}>
      <DialogContent keepOnOutsideClick className="flex max-h-[85vh] w-[48rem] max-w-[calc(100vw-2rem)] flex-col gap-3 px-5 pt-4 pb-4">
        <div className="flex flex-col gap-2 pr-8">
          <DialogTitle>
            Add {group.name} subtitles to {season.title}
          </DialogTitle>
          <DialogDescription>
            Each episode starts with its best result where it lacks {group.name}: made for its release first, then a
            full subtitle, with or without HI as the rules want.
            {downloads !== null && ` Each one is a download of ${service}’s daily quota.`}
          </DialogDescription>
        </div>
        <ul className="flex min-h-0 flex-col divide-y overflow-y-auto rounded-md border" aria-label="Episodes">
          {choices.map((choice, row) => {
            const value = chosen[row] ?? null;
            return (
              <li key={choice.path} className="flex items-center gap-3 px-3 py-1.5 text-xs">
                <span className="flex min-w-0 flex-col">
                  <span className="truncate font-medium" title={choice.label}>
                    {choice.label}
                  </span>
                  {(!choice.missing || choice.locked) && (
                    <span className="text-2xs text-muted-foreground">
                      {choice.locked ? "Being written" : `Has ${group.name} already`}
                    </span>
                  )}
                </span>
                {choice.candidates.length === 0 ? (
                  <span className="ml-auto w-80 shrink-0 text-muted-foreground">No result for this episode alone</span>
                ) : (
                  <select
                    aria-label={`${group.name} subtitle for ${choice.label}`}
                    value={value ?? ""}
                    disabled={choice.locked}
                    onChange={(e) =>
                      setChosen((current) => current.map((url, i) => (i === row ? e.target.value || null : url)))
                    }
                    className={cn(
                      "ml-auto h-7 w-80 shrink-0 rounded-md border bg-background px-2 text-xs focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-60",
                      value === null && "text-muted-foreground",
                    )}
                  >
                    <option value="">— not added</option>
                    {choice.candidates.map((subtitle) => (
                      <option key={subtitle.url} value={subtitle.url}>
                        {optionText(subtitle, choice.path)}
                      </option>
                    ))}
                  </select>
                )}
              </li>
            );
          })}
        </ul>
        <div className="mt-1 flex items-center gap-2">
          <span
            className={cn("text-xs tabular-nums", why !== null && picked.length > 0 ? "text-warning" : "text-muted-foreground")}
            role="status"
          >
            {picked.length} of {choices.length} episodes · {downloadsText(picked.length, downloads)}
            {why !== null && picked.length > 0 && ` · ${why}`}
          </span>
          <Button size="sm" variant="outline" className="ml-auto" onClick={onCancel}>
            Cancel
          </Button>
          <Button size="sm" {...blocked} className={className} onClick={() => why === null && onAdd(picked)}>
            {picked.length === 1 ? "Add 1 subtitle" : `Add ${picked.length} subtitles`}
          </Button>
        </div>
      </DialogContent>
    </Dialog>
  );
}
