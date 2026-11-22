import { AudioLines, Captions, FileQuestion, Film } from "lucide-react";
import type { TrackKind, Track_Serialize } from "@/bindings";
import { cn } from "@/lib/utils";

// #, type, language, IETF tag, title, codec, channels, cues, flags
const COLUMNS = "grid-cols-[3rem_7.5rem_4.5rem_6rem_minmax(12rem,1fr)_10rem_4.5rem_4.5rem_15rem]";

const KIND: Record<TrackKind, { label: string; icon: typeof Film; className: string }> = {
  video: { label: "Video", icon: Film, className: "text-category-video" },
  audio: { label: "Audio", icon: AudioLines, className: "text-category-audio" },
  subtitles: { label: "Subtitles", icon: Captions, className: "text-category-subtitle" },
  other: { label: "Other", icon: FileQuestion, className: "text-muted-foreground" },
};

type TrackTableProps = {
  fileName: string;
  tracks: Track_Serialize[];
};

/** Tracks of one file as reported by `mkvmerge -J`. Rows as a grid with table roles (style guide 6). */
export function TrackTable({ fileName, tracks }: TrackTableProps) {
  return (
    <div role="table" aria-label={`Tracks of ${fileName}`} aria-rowcount={tracks.length + 1} className="min-w-max">
      <div
        role="row"
        className={cn(
          "sticky top-0 z-10 grid h-8 items-center gap-x-3 border-b bg-card px-4",
          "text-2xs font-semibold uppercase tracking-wider text-muted-foreground",
          COLUMNS,
        )}
      >
        <span role="columnheader">#</span>
        <span role="columnheader">Type</span>
        <span role="columnheader">Lang</span>
        <span role="columnheader">IETF</span>
        <span role="columnheader">Title</span>
        <span role="columnheader">Codec</span>
        <span role="columnheader">Ch.</span>
        <span role="columnheader" title="Entries of a subtitle track; few entries usually mean forced subtitles">
          Cues
        </span>
        <span role="columnheader">Flags</span>
      </div>
      {tracks.map((track) => (
        <TrackRow key={track.id} track={track} />
      ))}
    </div>
  );
}

function TrackRow({ track }: { track: Track_Serialize }) {
  const kind = KIND[track.kind];
  const Icon = kind.icon;
  return (
    <div
      role="row"
      className={cn(
        "grid items-center gap-x-3 border-b px-4 py-1.5 text-sm hover:bg-accent/50",
        !track.flags.enabled && "opacity-70",
        COLUMNS,
      )}
    >
      <span role="cell" className="tabular-nums text-muted-foreground">
        {track.id}
      </span>
      <span role="cell" className="flex items-center gap-1.5">
        <Icon className={cn("h-4 w-4 shrink-0", kind.className)} aria-hidden />
        {kind.label}
      </span>
      <span role="cell">
        <LanguageBadge code={track.language} />
      </span>
      <span role="cell" className="truncate font-mono text-xs text-muted-foreground">
        {track.languageIetf ?? "–"}
      </span>
      <span role="cell" className="truncate select-text" title={track.name ?? undefined}>
        {track.name ?? <span className="text-muted-foreground">No title</span>}
      </span>
      <span role="cell" className="truncate text-xs text-muted-foreground" title={track.codec}>
        {track.codec}
      </span>
      <span role="cell" className="tabular-nums text-muted-foreground">
        {track.channels ?? "–"}
      </span>
      <span role="cell" className="tabular-nums text-muted-foreground">
        <CueCount track={track} />
      </span>
      <span role="cell" className="flex flex-wrap gap-1">
        <TrackFlagPills track={track} />
      </span>
    </div>
  );
}

/** Entries of a subtitle track: "~" marks an estimate from the index, "?" an unknown count. */
function CueCount({ track }: { track: Track_Serialize }) {
  if (track.kind !== "subtitles") return <>–</>;
  if (track.cues === null) {
    return <span title="The number of entries could not be determined.">?</span>;
  }
  const count = track.cues.toLocaleString();
  return track.cuesEstimated ? (
    <span title="Estimated from the file's index">~{count}</span>
  ) : (
    <>{count}</>
  );
}

function LanguageBadge({ code }: { code: string | null }) {
  return (
    <span className="inline-flex min-w-6 justify-center rounded-sm bg-muted px-1 font-mono text-2xs font-semibold uppercase">
      {code ?? "?"}
    </span>
  );
}

function TrackFlagPills({ track }: { track: Track_Serialize }) {
  const { flags } = track;
  const pills: { label: string; title: string; className?: string }[] = [];
  if (flags.default) pills.push({ label: "Default", title: "Default track", className: "border-primary/50 text-primary" });
  if (flags.forced) pills.push({ label: "Forced", title: "Forced display" });
  if (flags.hearingImpaired) pills.push({ label: "HI", title: "Hearing impaired" });
  if (flags.visualImpaired) pills.push({ label: "VI", title: "Visual impaired (audio description)" });
  if (flags.commentary) pills.push({ label: "Comm.", title: "Commentary" });
  if (flags.original) pills.push({ label: "Original", title: "Original language" });
  if (!flags.enabled) pills.push({ label: "Disabled", title: "Track is disabled" });

  return pills.map((pill) => (
    <span
      key={pill.label}
      title={pill.title}
      className={cn("rounded-pill border px-1.5 text-2xs font-medium text-muted-foreground", pill.className)}
    >
      {pill.label}
    </span>
  ));
}
