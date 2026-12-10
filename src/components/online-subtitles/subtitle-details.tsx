import { Check } from "lucide-react";
import type { SubdlSubtitle_Serialize as SubdlSubtitle } from "@/bindings";
import { episodeLabel, sourceName } from "@/lib/subdl";

const SECTION_LABEL = "text-2xs font-semibold tracking-wider text-muted-foreground uppercase";
const INFO_CHIP = "inline-flex h-6 items-center rounded-pill bg-muted px-2.5 text-2xs font-medium text-foreground/80";

/**
 * The chosen result (D71, laid out like the old app, D73): what it is, whether it was made for
 * the file, the releases it fits and the uploader's note. The download follows below it.
 * `fileName`: the listed file the search was for.
 */
export function SubtitleDetails({ subtitle, fileName }: { subtitle: SubdlSubtitle | null; fileName: string | null }) {
  if (subtitle === null) {
    return (
      <p className="flex flex-col items-center gap-2 px-4 py-10 text-center text-sm text-muted-foreground">
        Choose a subtitle to see its details.
      </p>
    );
  }
  const episode = episodeLabel(subtitle);
  const language = subtitle.languageName
    ? subtitle.languageName.charAt(0).toUpperCase() + subtitle.languageName.slice(1)
    : subtitle.language;
  const service = sourceName(subtitle.source);
  const openSubtitles = subtitle.source === "openSubtitles";
  const chips = [
    language,
    service,
    episode,
    subtitle.fps ? `${subtitle.fps} fps` : null,
    subtitle.hearingImpaired ? "Hearing impaired" : null,
    subtitle.foreignPartsOnly ? "Forced" : null,
    subtitle.machineTranslated ? "Machine translated" : null,
    subtitle.downloadCount !== null ? `${subtitle.downloadCount.toLocaleString()} downloads` : null,
  ].filter((chip): chip is string => Boolean(chip));
  const releases = subtitle.releases.length > 0 ? subtitle.releases : [subtitle.releaseName].filter(Boolean);

  return (
    <div className="flex flex-col">
      <div className="flex flex-col gap-2.5 border-b px-5 pt-4 pb-3.5">
        <span className={SECTION_LABEL}>Selected subtitle</span>
        <h3 className="text-base leading-snug font-bold break-all select-text">
          {subtitle.releaseName || subtitle.archiveName || "—"}
        </h3>
        <div className="flex flex-wrap items-center gap-1.5">
          {chips.map((chip) => (
            <span key={chip} className={INFO_CHIP}>
              {chip}
            </span>
          ))}
        </div>
        {subtitle.author && <span className="text-xs text-muted-foreground">by {subtitle.author}</span>}
        {subtitle.archiveName && (
          <span className="text-xs text-muted-foreground">
            {openSubtitles ? "File on OpenSubtitles" : "Archive on SubDL"}:{" "}
            <span className="font-mono text-2xs break-all select-text">{subtitle.archiveName}</span>
          </span>
        )}
      </div>

      <div className="flex flex-col gap-4 px-5 py-3.5">
        {fileName !== null && subtitle.fits && (
          <div role="status" className="flex items-start gap-2.5 rounded-lg border border-success bg-success/10 px-3 py-2 text-sm">
            <Check className="mt-0.5 h-4 w-4 shrink-0 text-success" aria-hidden />
            <span>
              <span className="font-semibold">Same release.</span>{" "}
              <span className="text-muted-foreground">
                {subtitle.moviehashMatch
                  ? "OpenSubtitles found it by your video’s hash, so it most likely needs no sync."
                  : "Made for your file, so it most likely needs no sync."}
              </span>
            </span>
          </div>
        )}

        <div className="flex flex-col gap-1.5">
          <span className={SECTION_LABEL}>Fits these releases</span>
          <ul className="flex flex-col gap-1 font-mono text-2xs">
            {releases.map((release) => (
              <li key={release} className="break-all text-muted-foreground select-text">
                {release}
              </li>
            ))}
          </ul>
          {subtitle.releases.length === 0 && (
            <span className="text-xs text-muted-foreground">{service} lists no other releases for this subtitle.</span>
          )}
        </div>

        {subtitle.comment?.trim() && (
          <div className="flex flex-col gap-1.5">
            <span className={SECTION_LABEL}>Uploader’s note</span>
            <p className="text-xs whitespace-pre-line text-muted-foreground select-text">{subtitle.comment}</p>
          </div>
        )}
      </div>
    </div>
  );
}
