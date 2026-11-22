import { useState } from "react";
import { AudioLines, Captions, Check, FileQuestion, Film, RotateCcw, TriangleAlert } from "lucide-react";
import type {
  Decision_Serialize,
  Proposal_Serialize,
  SubtitleKind,
  TrackChange_Deserialize,
  TrackKind,
  TrackProposal_Serialize,
  Track_Serialize,
} from "@/bindings";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

// new position, action, file position, type, language, IETF tag, title, codec, channels, cues,
// six flags, why
const COLUMNS =
  "grid-cols-[2.5rem_7rem_2.5rem_7.5rem_4.5rem_6rem_minmax(12rem,1fr)_10rem_4.5rem_4.5rem_repeat(6,4.25rem)_4rem]";

const FOCUS = "outline-hidden focus-visible:ring-[3px] focus-visible:ring-ring/50";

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

export type FlagKey = "default" | "forced" | "hearingImpaired" | "commentary" | "original" | "enabled";

const FLAGS: Record<FlagKey, { label: string; title: string }> = {
  default: { label: "Default", title: "Default track" },
  forced: { label: "Forced", title: "Forced display" },
  hearingImpaired: { label: "HI", title: "Hearing impaired" },
  commentary: { label: "Comm.", title: "Commentary" },
  original: { label: "Orig.", title: "Original language" },
  enabled: { label: "Enabled", title: "Track is enabled" },
};

/** Every flag column, in the order shown. */
const FLAG_KEYS = Object.keys(FLAGS) as FlagKey[];

/** The flags a track of this kind can carry, in the order they are shown. */
export function flagsFor(kind: TrackKind): FlagKey[] {
  switch (kind) {
    case "video":
      return ["default", "original", "enabled"];
    case "audio":
      return ["default", "hearingImpaired", "commentary", "original", "enabled"];
    case "subtitles":
      return ["default", "forced", "hearingImpaired", "commentary", "original", "enabled"];
    case "other":
      return [];
  }
}

/** True if the user set anything for this track. */
export function hasManual(proposal: TrackProposal_Serialize): boolean {
  return proposal.keepManual || FLAG_KEYS.some((key) => proposal[key].manual);
}

/** Every line of "Why" for one track. */
export function reasons(proposal: TrackProposal_Serialize): string[] {
  const lines = [proposal.keepReason];
  if (proposal.subtitleKind && proposal.subtitleKindReason) {
    lines.push(`Kind ${SUBTITLE_KIND[proposal.subtitleKind]}: ${proposal.subtitleKindReason}`);
  }
  for (const key of FLAG_KEYS) {
    const decision: Decision_Serialize = proposal[key];
    if (decision.reason) lines.push(`${FLAGS[key].label} ${decision.value ? "on" : "off"}: ${decision.reason}`);
  }
  return lines;
}

type TrackTableProps = {
  fileName: string;
  tracks: Track_Serialize[];
  proposal: Proposal_Serialize;
  /** One change of the user to a track (D23). */
  onChange: (trackId: number, change: TrackChange_Deserialize) => void;
  /** Drops the user's changes to a track, or to the whole file (`null`). */
  onRevert: (trackId: number | null) => void;
};

/**
 * Tracks of one file in the proposed order (D22): kept tracks first, then the removed ones, each
 * with the proposed flags and, on request, why. Keeping and flags can be changed per track (D23).
 * Rows as a grid with table roles (style guide 6).
 */
export function TrackTable({ fileName, tracks, proposal, onChange, onRevert }: TrackTableProps) {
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
        onChange={(change) => onChange(p.id, change)}
        onRevert={() => onRevert(p.id)}
      />
    );
  };

  return (
    <div className="flex min-w-max flex-col">
      <ProposalSummary proposal={proposal} onRevertAll={() => onRevert(null)} />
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
          {FLAG_KEYS.map((key) => (
            <span
              key={key}
              role="columnheader"
              title={
                key === "default"
                  ? "Default track: one per kind (audio, subtitles). Click to choose; click again to clear."
                  : `${FLAGS[key].title}. Click to switch.`
              }
            >
              {FLAGS[key].label}
            </span>
          ))}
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

/** Which profile applies, where the original language comes from, warnings and the user's changes. */
function ProposalSummary({ proposal, onRevertAll }: { proposal: Proposal_Serialize; onRevertAll: () => void }) {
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
      {proposal.warnings.map((warning) => (
        <p key={warning} role="status" className="flex items-center gap-1.5 text-warning">
          <TriangleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
          {warning}
        </p>
      ))}
      <p className="flex items-center gap-2">
        <span className="tabular-nums text-muted-foreground">
          {proposal.editCount === 0
            ? "No changes by you"
            : `${proposal.editCount} ${proposal.editCount === 1 ? "change" : "changes"} by you`}
        </span>
        <Button
          size="sm"
          variant="outline"
          className="h-7 px-2 text-xs"
          disabled={proposal.editCount === 0}
          onClick={onRevertAll}
        >
          <RotateCcw aria-hidden />
          Revert all changes
        </Button>
      </p>
      <p className="flex flex-wrap items-center gap-x-3 gap-y-1 text-muted-foreground">
        <span className="flex items-center gap-1">
          <span className="inline-flex h-3.5 w-3.5 items-center justify-center rounded-sm border border-primary bg-primary text-primary-foreground">
            <Check className="h-2.5 w-2.5" aria-hidden />
          </span>
          on
        </span>
        <span className="flex items-center gap-1">
          <span className="inline-flex h-3.5 w-3.5 items-center justify-center rounded-full border border-primary">
            <span className="h-1.5 w-1.5 rounded-full bg-primary" />
          </span>
          default track (one per kind)
        </span>
        <span className="flex items-center gap-1">
          <span className="h-1.5 w-1.5 rounded-full bg-primary" aria-hidden />
          set by you
        </span>
        <span>Click a value you set again to return to the proposal.</span>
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
  onChange: (change: TrackChange_Deserialize) => void;
  onRevert: () => void;
};

function TrackRow({ track, proposal, position, expanded, onToggle, onChange, onRevert }: TrackRowProps) {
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
        <span role="cell">
          <KeepSwitch
            track={track}
            proposal={proposal}
            onSwitch={() => onChange({ flag: "keep", value: !proposal.keep })}
          />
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
          {track.flags.visualImpaired && (
            <span
              title="Visual impaired (audio description)"
              className="shrink-0 rounded-pill border px-1.5 text-2xs font-medium text-muted-foreground"
            >
              VI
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
        {FLAG_KEYS.map((key) => (
          <FlagCell
            key={key}
            flag={key}
            trackId={track.id}
            applicable={flagsFor(track.kind).includes(key)}
            kept={proposal.keep}
            inFile={track.flags[key]}
            decision={proposal[key]}
            onSwitch={() => onChange({ flag: key, value: !proposal[key].value })}
          />
        ))}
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
        <div role="row" id={reasonsId} className="flex items-start gap-4 border-b bg-muted/40 px-4 py-2">
          <ul role="cell" className="flex flex-1 list-disc flex-col gap-0.5 pl-5 text-xs select-text">
            {reasons(proposal).map((reason) => (
              <li key={reason}>{reason}</li>
            ))}
          </ul>
          {hasManual(proposal) && (
            <span role="cell">
              <Button size="sm" variant="outline" className="h-7 px-2 text-xs" onClick={onRevert}>
                <RotateCcw aria-hidden />
                Reset this track
              </Button>
            </span>
          )}
        </div>
      )}
    </>
  );
}

/** Keep or remove the track; a dot marks a choice the user made. */
function KeepSwitch({
  track,
  proposal,
  onSwitch,
}: {
  track: Track_Serialize;
  proposal: TrackProposal_Serialize;
  onSwitch: () => void;
}) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={proposal.keep}
      aria-label={`Keep track ${track.id}`}
      title={proposal.keep ? "Kept – click to remove" : "Removed – click to keep"}
      onClick={onSwitch}
      className={cn("inline-flex items-center gap-1.5 rounded-md px-1 py-0.5 hover:bg-accent", FOCUS)}
    >
      <span
        aria-hidden
        className={cn(
          "relative h-4 w-7 shrink-0 rounded-pill transition-colors",
          proposal.keep ? "bg-success" : "bg-muted-foreground/40",
        )}
      >
        <span
          className={cn(
            "absolute top-0.5 h-3 w-3 rounded-pill bg-background transition-all",
            proposal.keep ? "left-3.5" : "left-0.5",
          )}
        />
      </span>
      {proposal.keep ? "Keep" : "Remove"}
      {proposal.keepManual && <ManualDot />}
    </button>
  );
}

type FlagCellProps = {
  flag: FlagKey;
  trackId: number;
  /** False for flags the kind of track cannot carry (e.g. Forced on audio). */
  applicable: boolean;
  /** A removed track shows its flags as they are in the file, not to be changed. */
  kept: boolean;
  inFile: boolean;
  decision: Decision_Serialize;
  onSwitch: () => void;
};

/**
 * One flag of one track: a checkbox (ticked = on), for Default a round choice, since a player
 * takes one default track per kind. A dot beside it if the user set the value (style guide
 * "Flag-Spalten").
 */
function FlagCell({ flag, trackId, applicable, kept, inFile, decision, onSwitch }: FlagCellProps) {
  if (!applicable) {
    return (
      <span role="cell" className="text-muted-foreground" aria-label="Not applicable">
        –
      </span>
    );
  }
  const { title } = FLAGS[flag];
  const on = kept ? decision.value : inFile;
  const choice = flag === "default";
  return (
    <span role="cell" className="flex items-center gap-1">
      <button
        type="button"
        // Default is chosen per kind but can also be cleared, so a pressed button, not a radio.
        {...(choice ? { "aria-pressed": on } : { role: "checkbox", "aria-checked": on })}
        aria-label={`${title}, track ${trackId}`}
        disabled={!kept}
        onClick={onSwitch}
        title={
          kept
            ? `${title}: ${on ? "on" : "off"}${decision.reason ? ` – ${decision.reason}` : ""}`
            : `${title} in the file (the track is removed)`
        }
        className={cn(
          "inline-flex h-4 w-4 shrink-0 items-center justify-center border disabled:opacity-50",
          choice ? "rounded-full" : "rounded-sm",
          FOCUS,
          on && !choice && "border-primary bg-primary text-primary-foreground",
          on && choice && "border-primary",
          !on && "border-input bg-background",
        )}
      >
        {on && !choice && <Check className="h-3 w-3" aria-hidden />}
        {on && choice && <span className="h-2 w-2 rounded-full bg-primary" aria-hidden />}
      </button>
      {kept && decision.manual && <ManualDot />}
    </span>
  );
}

/** Style guide "changed value": a dot in the primary colour, named for screen readers. */
function ManualDot() {
  return (
    <>
      <span className="h-1.5 w-1.5 shrink-0 rounded-full bg-primary" aria-hidden />
      <span className="sr-only"> (set by you)</span>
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
