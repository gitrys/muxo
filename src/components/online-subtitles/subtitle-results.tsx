import type { SubdlLanguageGroup_Serialize as SubdlGroup, SubdlSubtitle_Serialize as SubdlSubtitle } from "@/bindings";
import { CodeBadge } from "@/components/original-language-picker";
import { episodeLabel, hintSourceText } from "@/lib/subdl";
import { cn } from "@/lib/utils";

/** A flag the provider set ("HI"): filled. */
export const SET_FLAG_PILL = "inline-flex items-center rounded-pill bg-muted px-1.5 text-2xs font-medium text-foreground/80";
/** A flag Muxo only guesses ("Forced?"): outlined, with a question mark (style guide, "Vorschlags-Pill"). */
export const GUESSED_FLAG_PILL =
  "inline-flex items-center rounded-pill border border-warning/50 px-1.5 text-2xs font-medium text-warning";
/** "Same release" (style guide, "Fit-Pill"): outlined, so it does not read as a warning. */
export const FIT_PILL =
  "inline-flex items-center rounded-pill border border-success/50 px-1.5 text-2xs font-medium text-success";

/** The pills of a result: same release, SubDL's HI, the guessed flags. */
export function SubtitlePills({ subtitle }: { subtitle: SubdlSubtitle }) {
  const { hints } = subtitle;
  const episode = episodeLabel(subtitle);
  return (
    <>
      {subtitle.fits && (
        <span className={FIT_PILL} title="The release name is the name of your file">
          Same release
        </span>
      )}
      {episode && <span className="text-xs tabular-nums text-muted-foreground">{episode}</span>}
      {subtitle.hearingImpaired && hints.noHi === null && (
        <span className={SET_FLAG_PILL} title="SubDL marks it for the hearing impaired">
          HI
        </span>
      )}
      {!subtitle.hearingImpaired && hints.hearingImpaired !== null && (
        <span className={GUESSED_FLAG_PILL} title={`Guessed from ${hintSourceText(hints.hearingImpaired)}`}>
          HI?
        </span>
      )}
      {hints.noHi !== null && (
        <span className={GUESSED_FLAG_PILL} title={`Without HI, guessed from ${hintSourceText(hints.noHi)}`}>
          No HI?
        </span>
      )}
      {hints.forced !== null && (
        <span className={GUESSED_FLAG_PILL} title={`Guessed from ${hintSourceText(hints.forced)}`}>
          Forced?
        </span>
      )}
    </>
  );
}

/** The results, grouped by language; a row shows its details on the right. */
export function SubtitleResults({
  groups,
  selectedUrl,
  onSelect,
}: {
  groups: readonly SubdlGroup[];
  selectedUrl: string | null;
  onSelect: (url: string) => void;
}) {
  return (
    <div className="flex flex-col gap-4">
      {groups.map((group) => (
        <section key={group.code} aria-label={group.name} className="flex flex-col gap-1">
          <h3 className="flex items-center gap-2 px-1.5 pb-1">
            {group.code && <CodeBadge code={group.code} />}
            <span className="text-2xs font-semibold tracking-wider text-muted-foreground uppercase">{group.name}</span>
            <span className="text-2xs tabular-nums text-muted-foreground">{group.subtitles.length}</span>
          </h3>
          <ul className="flex flex-col gap-0.5">
            {group.subtitles.map((subtitle) => {
              const selected = subtitle.url === selectedUrl;
              return (
                <li key={subtitle.url}>
                  <button
                    type="button"
                    onClick={() => onSelect(subtitle.url)}
                    aria-current={selected ? "true" : undefined}
                    title={subtitle.releaseName}
                    className={cn(
                      "flex w-full flex-col gap-1 rounded-md border border-transparent px-2.5 py-1.5 text-left transition-colors",
                      "hover:bg-accent focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring",
                      selected && "border-primary/50 bg-primary/10 hover:bg-primary/15",
                    )}
                  >
                    <span className="truncate text-sm">{subtitle.releaseName || subtitle.archiveName || "Unnamed"}</span>
                    <span className="flex flex-wrap items-center gap-1.5">
                      <SubtitlePills subtitle={subtitle} />
                      {subtitle.author && (
                        <span className="truncate text-xs text-muted-foreground">by {subtitle.author}</span>
                      )}
                    </span>
                  </button>
                </li>
              );
            })}
          </ul>
        </section>
      ))}
    </div>
  );
}
