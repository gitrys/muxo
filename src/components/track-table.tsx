import { useState } from "react";
import { AudioLines, Captions, Check, FileQuestion, Film, X } from "lucide-react";
import type {
  Decision_Serialize,
  Proposal_Serialize,
  SubtitleKind,
  TrackKind,
  TrackProposal_Serialize,
  Track_Serialize,
} from "@/bindings";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

// new position, action, file position, type, language, IETF tag, title, codec, channels, cues,
// flags, why
const COLUMNS =
  "grid-cols-[2.5rem_5.5rem_2.5rem_7.5rem_4.5rem_6rem_minmax(12rem,1fr)_10rem_4.5rem_4.5rem_17rem_4rem]";

const KIND: Record<TrackKind, { label: string; icon: typeof Film; className: string }> = {
  video: { label: "Video", icon: Film, className: "text-category-video" },
  audio: { label: "Audio", icon: AudioLines, className: "text-category-audio" },
  subtitles: { label: "Subtitles", icon: Captions, className: "text-category-subtitle" },
  other: { label: "Other", icon: FileQuestion, className: "text-muted-foreground" },
};

const SUBTITLE_KIND: Record<SubtitleKind, string> = {
  forced: "Forced",
  full: "Full",
  sdh: "SDH",
  commentary: "Commentary",
};

type TrackTableProps = {
  fileName: string;
  tracks: Track_Serialize[];
  proposal: Proposal_Serialize;
};

/**
 * Tracks of one file in the proposed order (D22): kept tracks first, then the removed ones, each
 * with the proposed flags and, on request, why. Rows as a grid with table roles (style guide 6).
 */
export function TrackTable({ fileName, tracks, proposal }: TrackTableProps) {
  const [open, setOpen] = useState<ReadonlySet<number>>(new Set());
  const byId = new Map(tracks.map((track) => [track.id, track]));
  const kept = proposal.tracks.filter((p) => p.keep);
  const removed = proposal.tracks.filter((p) => !p.keep);

  function toggle(id: number) {
    setOpen((current) => {
      const next = new Set(current);
      if (!next.delete(id)) next.add(id);
      return next;
    });
  }

  const row = (p: TrackProposal_Serialize, position: number | null) => {
    const track = byId.get(p.id);
    if (!track) return null;
    return (
      <TrackRow
        key={p.id}
        track={track}
        proposal={p}
        position={position}
        expanded={open.has(p.id)}
        onToggle={() => toggle(p.id)}
      />
    );
  };

  return (
    <div className="flex min-w-max flex-col">
      <ProposalSummary proposal={proposal} />
      <div role="table" aria-label={`Tracks of ${fileName}`} className="min-w-max">
        <div
          role="row"
          className={cn(
            "sticky top-0 z-10 grid h-8 items-center gap-x-3 border-b bg-card px-4",
            "text-2xs font-semibold uppercase tracking-wider text-muted-foreground",
            COLUMNS,
          )}
        >
          <span role="columnheader" title="Position after the remux">
            #
          </span>
          <span role="columnheader">Action</span>
          <span role="columnheader" title="Position in the file">
            File
          </span>
          <span role="columnheader">Type</span>
          <span role="columnheader">Lang</span>
          <span role="columnheader">IETF</span>
          <span role="columnheader">Title</span>
          <span role="columnheader">Codec</span>
          <span role="columnheader">Ch.</span>
          <span role="columnheader" title="Entries of a subtitle track; few entries usually mean forced subtitles">
            Cues
          </span>
          <span role="columnheader" title="Proposed flags; + set by the proposal, − cleared">
            Flags
          </span>
          <span role="columnheader">
            <span className="sr-only">Reasons</span>
          </span>
        </div>
        {kept.map((p, i) => row(p, i + 1))}
        {removed.length > 0 && (
          <div role="row" className="border-b bg-muted/40 px-4 py-1.5">
            <span role="cell" className="text-2xs font-semibold uppercase tracking-wider text-muted-foreground">
              Removed <span className="tabular-nums opacity-70">{removed.length}</span>
            </span>
          </div>
        )}
        {removed.map((p) => row(p, null))}
      </div>
    </div>
  );
}

/** Which profile applies and where the original language comes from. */
function ProposalSummary({ proposal }: { proposal: Proposal_Serialize }) {
  return (
    <div className="flex flex-col gap-1 border-b px-4 py-2 text-xs">
      <p>
        <span className="font-semibold">Profile:</span> {proposal.profile ?? "none"}{" "}
        <span className="text-muted-foreground">· {proposal.profileReason}</span>
      </p>
      <p className="flex flex-wrap items-center gap-1">
        <span className="font-semibold">Original language:</span>
        {proposal.originalLanguage ? <LanguageBadge code={proposal.originalLanguage} /> : "unknown"}
        <span className="text-muted-foreground">· {proposal.originalLanguageReason}</span>
      </p>
    </div>
  );
}

type TrackRowProps = {
  track: Track_Serialize;
  proposal: TrackProposal_Serialize;
  /** Position after the remux; `null` for a removed track. */
  position: number | null;
  expanded: boolean;
  onToggle: () => void;
};

function TrackRow({ track, proposal, position, expanded, onToggle }: TrackRowProps) {
  const kind = KIND[track.kind];
  const Icon = kind.icon;
  const reasonsId = `track-reasons-${track.id}`;
  return (
    <>
      <div
        role="row"
        className={cn(
          "grid items-center gap-x-3 border-b px-4 py-1.5 text-sm hover:bg-accent/50",
          !proposal.keep && "opacity-70",
          COLUMNS,
        )}
      >
        <span role="cell" className="tabular-nums">
          {position ?? <span className="text-muted-foreground">–</span>}
        </span>
        <span role="cell" className="flex items-center gap-1">
          {proposal.keep ? (
            <>
              <Check className="h-4 w-4 shrink-0 text-success" aria-hidden />
              Keep
            </>
          ) : (
            <>
              <X className="h-4 w-4 shrink-0 text-destructive" aria-hidden />
              Remove
            </>
          )}
        </span>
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
        <span role="cell" className="flex min-w-0 items-center gap-1.5">
          <span className="truncate select-text" title={track.name ?? undefined}>
            {track.name ?? <span className="text-muted-foreground">No title</span>}
          </span>
          {proposal.subtitleKind && (
            <span className="shrink-0 rounded-pill bg-muted px-1.5 text-2xs font-medium text-muted-foreground">
              {SUBTITLE_KIND[proposal.subtitleKind]}
            </span>
          )}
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
          <FlagPills track={track} proposal={proposal} />
        </span>
        <span role="cell">
          <Button
            size="sm"
            variant="ghost"
            className="h-6 px-2 text-xs"
            aria-expanded={expanded}
            aria-controls={reasonsId}
            aria-label={`Why: reasons for track ${track.id}`}
            onClick={onToggle}
          >
            Why
          </Button>
        </span>
      </div>
      {expanded && (
        <div role="row" id={reasonsId} className="border-b bg-muted/40 px-4 py-2">
          <ul role="cell" className="flex list-disc flex-col gap-0.5 pl-5 text-xs select-text">
            {reasons(proposal).map((reason) => (
              <li key={reason}>{reason}</li>
            ))}
          </ul>
        </div>
      )}
    </>
  );
}

const FLAG_LABELS: { key: FlagKey; label: string; title: string }[] = [
  { key: "default", label: "Default", title: "Default track" },
  { key: "forced", label: "Forced", title: "Forced display" },
  { key: "hearingImpaired", label: "HI", title: "Hearing impaired" },
  { key: "commentary", label: "Comm.", title: "Commentary" },
  { key: "original", label: "Original", title: "Original language" },
];

type FlagKey = "default" | "forced" | "hearingImpaired" | "commentary" | "original";

/** Every line of "Why" for one track. */
export function reasons(proposal: TrackProposal_Serialize): string[] {
  const lines = [proposal.keepReason];
  if (proposal.subtitleKind && proposal.subtitleKindReason) {
    lines.push(`Kind ${SUBTITLE_KIND[proposal.subtitleKind]}: ${proposal.subtitleKindReason}`);
  }
  for (const { key, label } of FLAG_LABELS) {
    const decision: Decision_Serialize = proposal[key];
    if (decision.reason) lines.push(`${label} ${decision.value ? "on" : "off"}: ${decision.reason}`);
  }
  return lines;
}

/** Proposed flags: unchanged ones plain, set ones with "+", cleared ones struck through with "−". */
function FlagPills({ track, proposal }: { track: Track_Serialize; proposal: TrackProposal_Serialize }) {
  const pills = FLAG_LABELS.flatMap(({ key, label, title }) => {
    const before = track.flags[key];
    const after = proposal[key].value;
    if (!before && !after) return [];
    const change = before === after ? "same" : after ? "added" : "removed";
    return [{ key, label, title, change }];
  });
  return (
    <>
      {pills.map(({ key, label, title, change }) => (
        <span
          key={key}
          title={
            change === "added"
              ? `${title}: set by the proposal`
              : change === "removed"
                ? `${title}: cleared by the proposal`
                : title
          }
          className={cn(
            "rounded-pill border px-1.5 text-2xs font-medium text-muted-foreground",
            change === "same" && key === "default" && "border-primary/50 text-primary",
            change === "added" && "border-success/50 text-success",
            change === "removed" && "border-destructive/40 text-destructive line-through",
          )}
        >
          {change === "added" && <span aria-hidden>+</span>}
          {change === "removed" && <span aria-hidden>−</span>}
          {label}
          {change === "added" && <span className="sr-only"> (set by the proposal)</span>}
          {change === "removed" && <span className="sr-only"> (cleared by the proposal)</span>}
        </span>
      ))}
      {track.flags.visualImpaired && (
        <span
          title="Visual impaired (audio description)"
          className="rounded-pill border px-1.5 text-2xs font-medium text-muted-foreground"
        >
          VI
        </span>
      )}
      {!track.flags.enabled && (
        <span title="Track is disabled" className="rounded-pill border px-1.5 text-2xs font-medium text-muted-foreground">
          Disabled
        </span>
      )}
    </>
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
