import type { ReactNode } from "react";
import { Check } from "lucide-react";
import type { HintSource, SubdlSubtitle_Serialize as SubdlSubtitle } from "@/bindings";
import { CodeBadge } from "@/components/original-language-picker";
import { episodeLabel, hintSourceText } from "@/lib/subdl";
import { SubtitlePills } from "./subtitle-results";

function Field({ name, children }: { name: string; children: ReactNode }) {
  return (
    <>
      <dt className="text-muted-foreground">{name}</dt>
      <dd className="min-w-0 select-text break-words">{children}</dd>
    </>
  );
}

function hintText(source: HintSource | null): string {
  return source === null ? "No hint" : `Guessed from ${hintSourceText(source)}`;
}

/**
 * The chosen result in full (D71): release names, note, author and what Muxo guesses about
 * forced and HI, with where the guess comes from. `fileName`: the listed file the search is for,
 * to mark the release that is its name.
 */
export function SubtitleDetails({ subtitle, fileName }: { subtitle: SubdlSubtitle | null; fileName: string | null }) {
  if (subtitle === null) {
    return (
      <p className="flex flex-col items-center gap-2 px-4 py-10 text-center text-sm text-muted-foreground">
        Choose a subtitle to see its details.
      </p>
    );
  }
  const { hints } = subtitle;
  const episode = episodeLabel(subtitle);
  return (
    <div className="flex flex-col gap-4 px-4 py-3">
      <div className="flex flex-col gap-1.5">
        <h3 className="text-2xs font-semibold tracking-wider text-muted-foreground uppercase">Release</h3>
        <p className="select-text font-mono text-xs break-all">{subtitle.releaseName || "Unnamed"}</p>
        <span className="flex flex-wrap items-center gap-1.5">
          <SubtitlePills subtitle={subtitle} />
        </span>
      </div>

      <dl className="grid grid-cols-[6rem_1fr] gap-x-3 gap-y-1.5 text-xs">
        <Field name="Language">
          <span className="flex items-center gap-1.5">
            {subtitle.language && <CodeBadge code={subtitle.language} />}
            {subtitle.languageName ?? "Not given"}
          </span>
        </Field>
        {episode && <Field name="Episode">{episode}</Field>}
        {subtitle.fps && <Field name="Frame rate">{subtitle.fps} fps</Field>}
        {subtitle.author && <Field name="Uploaded by">{subtitle.author}</Field>}
        {subtitle.archiveName && (
          <Field name="Archive">
            <span className="font-mono text-2xs break-all">{subtitle.archiveName}</span>
          </Field>
        )}
        <Field name="HI">
          {subtitle.hearingImpaired ? "Marked by SubDL" : "Not marked by SubDL"}
          {hints.noHi !== null
            ? `; without HI: ${hintText(hints.noHi).toLowerCase()}`
            : hints.hearingImpaired !== null
              ? `; ${hintText(hints.hearingImpaired).toLowerCase()}`
              : ""}
        </Field>
        <Field name="Forced">{hintText(hints.forced)}</Field>
      </dl>

      {subtitle.comment && (
        <div className="flex flex-col gap-1.5">
          <h3 className="text-2xs font-semibold tracking-wider text-muted-foreground uppercase">Uploader’s note</h3>
          <p className="rounded-md bg-muted/40 px-2.5 py-2 text-xs whitespace-pre-wrap select-text">{subtitle.comment}</p>
        </div>
      )}

      {subtitle.releases.length > 0 && (
        <div className="flex flex-col gap-1.5">
          <h3 className="flex items-center gap-2 text-2xs font-semibold tracking-wider text-muted-foreground uppercase">
            Fits these releases
            <span className="font-normal tabular-nums normal-case">{subtitle.releases.length}</span>
          </h3>
          <ul className="flex flex-col gap-1">
            {subtitle.releases.map((release) => (
              <li key={release} className="select-text font-mono text-2xs break-all">
                {release}
              </li>
            ))}
          </ul>
        </div>
      )}

      {fileName !== null && (
        <p className="flex items-start gap-1.5 text-xs text-muted-foreground">
          {subtitle.fits && <Check className="mt-0.5 h-3.5 w-3.5 shrink-0 text-success" aria-hidden />}
          <span>
            {subtitle.fits ? "Same release as " : "No listed release is "}
            <span className="select-text font-mono text-2xs break-all">{fileName}</span>
          </span>
        </p>
      )}
    </div>
  );
}
