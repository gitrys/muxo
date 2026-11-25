import {
  CircleAlert,
  CircleCheck,
  CircleX,
  CloudDownload,
  Download,
  FolderCog,
  LoaderCircle,
  RefreshCw,
  RotateCcw,
  TriangleAlert,
  X,
} from "lucide-react";
import {
  type OptionalToolStatus_Serialize,
  type PackageStatus_Serialize,
  type ProgramStatus_Serialize,
  type ToolPackage,
  type ToolJob_Serialize,
  type ToolSource,
  type ToolsStatus_Serialize,
  type ToolUpdate_Serialize,
} from "@/bindings";
import { useEffect } from "react";
import { BackButton, type BackTarget } from "@/components/back-button";
import { CopyButton } from "@/components/copy-button";
import { Button } from "@/components/ui/button";
import { keepAtTop, LINKED_FRAME } from "@/lib/linked";
import { toolCard } from "@/lib/navigation";
import { describeUpdateCheck } from "@/lib/tool-updates";
import { cn } from "@/lib/utils";

type JobActions = {
  /** Newest first, as the backend sends them. */
  /** The newest installation of each package, from the backend (D84). */
  toolJobs: ToolJob_Serialize[];
  actionError: string | null;
  onInstall: (pkg: ToolPackage) => void;
  /** Updates a package to its newest release (D67). */
  onUpdate: (pkg: ToolPackage) => void;
  /** What the last update check found; null before one. */
  updates: ToolUpdate_Serialize[] | null;
  onCancel: (id: number) => void;
  onRetry: (id: number) => void;
};

type ToolsPanelProps = JobActions & {
  status: ToolsStatus_Serialize | null;
  checking: boolean;
  error: string | null;
  onCheck: () => void;
  /** Opens Settings › Tools, where the folders are chosen (D30). */
  onOpenSettings: () => void;
  checkingUpdates: boolean;
  updateError: string | null;
  onCheckUpdates: () => void;
  /** A card a link opens the view at (`toolCard`), framed for a moment (D80). */
  anchor?: string | null;
  onAnchorShown?: () => void;
  /** After a link was followed: where "Back to …" above the view leads (D80). */
  back?: BackTarget | null;
};

/** Frame and scroll margin of a card a link can open (D80). */
const CARD_LINK = cn("scroll-mt-4 ring-offset-4 ring-offset-background", LINKED_FRAME);

const SOURCE_LABELS: Record<ToolSource, string> = {
  setting: "chosen folder",
  envVar: "Environment variable",
  toolsFolder: "tools folder",
  path: "PATH",
  installed: "installed",
};

/** The external tools Muxo needs: per package each program with state, version and location. */
export function ToolsPanel({
  status,
  checking,
  error,
  onCheck,
  onOpenSettings,
  checkingUpdates,
  updateError,
  onCheckUpdates,
  anchor = null,
  onAnchorShown,
  back = null,
  ...jobActions
}: ToolsPanelProps) {
  // The card comes once the tools are checked; tried until it is there.
  useEffect(() => {
    if (anchor === null) return;
    const card = document.getElementById(anchor);
    if (!card) return;
    keepAtTop(card);
    onAnchorShown?.();
  });
  return (
    <section className="flex flex-col gap-4 p-4" aria-labelledby="tools-heading">
      {/* "Back to …" in the row of the buttons, as high as they are, so nothing moves (D80). */}
      <div className="flex items-center gap-3">
        <h2 id="tools-heading" className="mr-auto text-base font-bold">
          Tools
        </h2>
        {back !== null && <BackButton back={back} />}
        <Button size="sm" variant="outline" onClick={onCheck} disabled={checking}>
          <RefreshCw className={cn(checking && "animate-spin")} aria-hidden />
          {checking ? "Checking…" : "Check again"}
        </Button>
        <Button
          size="sm"
          variant="outline"
          onClick={onCheckUpdates}
          disabled={checkingUpdates || status === null}
          title="Looks up the newest releases on the internet"
        >
          <CloudDownload className={cn(checkingUpdates && "animate-pulse")} aria-hidden />
          {checkingUpdates ? "Looking for updates…" : "Check for updates"}
        </Button>
      </div>
      {(updateError || (jobActions.updates && status)) && (
        <p role="status" className="text-sm text-muted-foreground">
          {updateError ?? (jobActions.updates && status ? describeUpdateCheck(jobActions.updates, status.packages) : null)}
        </p>
      )}
      <p className="flex flex-wrap items-center gap-x-2 text-sm text-muted-foreground">
        Muxo looks for the tools by itself. To use them from a folder of your own, choose it in the settings.
        <Button size="sm" variant="ghost" className="h-7 px-2 text-xs" onClick={onOpenSettings}>
          <FolderCog aria-hidden />
          Settings › Tools
        </Button>
      </p>

      {error && (
        <div
          role="alert"
          className="flex items-center gap-2.5 rounded-lg border border-destructive bg-destructive/10 px-3 py-2 text-sm"
        >
          <CircleAlert className="h-4 w-4 shrink-0 text-destructive" aria-hidden />
          <span className="select-text">{error}</span>
        </div>
      )}

      {jobActions.actionError && (
        <div
          role="alert"
          className="flex items-center gap-2.5 rounded-lg border border-destructive bg-destructive/10 px-3 py-2 text-sm"
        >
          <CircleAlert className="h-4 w-4 shrink-0 text-destructive" aria-hidden />
          <span className="select-text">{jobActions.actionError}</span>
        </div>
      )}

      {status === null && !error && (
        <p className="flex items-center gap-2 text-sm text-muted-foreground">
          <LoaderCircle className="h-4 w-4 animate-spin text-primary" aria-hidden />
          Checking the tools…
        </p>
      )}

      {status?.packages.map((pkg) => (
        <PackageCard key={pkg.package} pkg={pkg} {...jobActions} />
      ))}
      {status &&
        (
          [
            ["7zip", status.sevenZip],
            ["mpv", status.mpv],
          ] as const
        ).map(([id, tool]) => (
          <section
            key={id}
            id={toolCard(id)}
            aria-label={tool.displayName}
            className={cn("flex flex-col gap-2 rounded-lg border bg-card p-4", CARD_LINK)}
          >
            <h3 className="text-sm font-semibold">{tool.displayName}</h3>
            <OptionalToolCard tool={tool} />
          </section>
        ))}
    </section>
  );
}

function PackageCard({ pkg, ...jobActions }: { pkg: PackageStatus_Serialize } & JobActions) {
  const headingId = `tools-${pkg.package}`;
  return (
    <section
      id={toolCard(pkg.package)}
      className={cn("flex flex-col gap-3 rounded-lg border bg-card p-3", CARD_LINK)}
      aria-labelledby={headingId}
    >
      <div className="flex items-center gap-2">
        <h3 id={headingId} className="text-sm font-semibold">
          {pkg.displayName}
        </h3>
        <PackageState pkg={pkg} />
      </div>

      {pkg.warning && (
        <p className="flex items-start gap-2 text-sm">
          <TriangleAlert className="mt-0.5 h-4 w-4 shrink-0 text-warning" aria-hidden />
          <span className="select-text">{pkg.warning}</span>
        </p>
      )}

      {pkg.folder !== null && (
        <p className="text-sm text-muted-foreground">
          Folder chosen in the settings: <span className="select-text text-foreground">{pkg.folder}</span>
        </p>
      )}

      {pkg.hint && (
        <p className="select-text rounded-md bg-muted px-2.5 py-2 text-sm">{pkg.hint}</p>
      )}

      <InstallArea pkg={pkg} {...jobActions} />

      <ProgramTable pkg={pkg} />
    </section>
  );
}

/** Ready, not complete, or for an optional package (D67) "Not installed" without alarm. */
export function PackageState({ pkg }: { pkg: PackageStatus_Serialize }) {
  if (pkg.ready) {
    return (
      <span className="flex items-center gap-1.5 text-xs text-success">
        <CircleCheck className="h-3.5 w-3.5" aria-hidden />
        Ready
      </span>
    );
  }
  if (pkg.optional && pkg.programs.every((p) => p.state.kind === "missing")) {
    return (
      <span className="flex items-center gap-1.5 text-xs text-muted-foreground">
        <CircleX className="h-3.5 w-3.5" aria-hidden />
        Not installed · optional
      </span>
    );
  }
  return (
    <span className="flex items-center gap-1.5 text-xs text-destructive">
      <CircleAlert className="h-3.5 w-3.5" aria-hidden />
      Not complete
    </span>
  );
}

/** Each program of a package with state, version and where it was found. */
export function ProgramTable({ pkg }: { pkg: PackageStatus_Serialize }) {
  return (
    <div role="table" aria-label={`${pkg.displayName} programs`} className="text-sm">
      <div role="row" className="grid grid-cols-[8rem_7rem_6rem_1fr] gap-3 border-b pb-1.5 text-xs text-muted-foreground">
        <span role="columnheader">Program</span>
        <span role="columnheader">State</span>
        <span role="columnheader">Version</span>
        <span role="columnheader">Location</span>
      </div>
      {pkg.programs.map((program) => (
        <ProgramRow key={program.name} program={program} />
      ))}
    </div>
  );
}

/**
 * Install button, progress of a running installation, or the outcome of the last one that did not
 * succeed. Nothing when the package is ready and no installation runs.
 */
function InstallArea({
  pkg,
  toolJobs,
  onInstall,
  onUpdate,
  onCancel,
  onRetry,
}: { pkg: PackageStatus_Serialize } & JobActions) {
  const job = toolJobs.find((j) => j.package === pkg.package);
  const active = job && (job.state === "queued" || job.state === "running");

  if (job && active) {
    const percent = job.progress === null ? null : Math.round(job.progress * 100);
    return (
      <div className="flex flex-col gap-2 rounded-md border px-3 py-2.5" aria-live="polite">
        <div className="flex items-center gap-2 text-sm">
          <LoaderCircle className="h-4 w-4 shrink-0 animate-spin text-primary" aria-hidden />
          <span className="font-medium">{job.title}</span>
          <span className="text-muted-foreground">
            {job.state === "queued" ? "Waiting…" : (job.message ?? "Starting…")}
          </span>
          <Button size="sm" variant="outline" className="ml-auto shrink-0" onClick={() => onCancel(job.job)}>
            <X aria-hidden />
            Cancel
          </Button>
        </div>
        <div
          role="progressbar"
          aria-label={`${job.title} progress`}
          aria-valuemin={0}
          aria-valuemax={100}
          aria-valuenow={percent ?? undefined}
          className="h-1.5 overflow-hidden rounded-pill bg-muted"
        >
          <div
            className={cn("h-full bg-primary transition-[width]", percent === null && "w-1/3 animate-pulse")}
            style={percent === null ? undefined : { width: `${percent}%` }}
          />
        </div>
      </div>
    );
  }

  const update = pkg.pendingUpdate;
  const failed =
    job && (job.state === "failed" || job.state === "cancelled" || job.state === "interrupted");
  if (pkg.ready && update === null) return null;
  if (job && failed) {
    // The title says what it was, e.g. "Update MKVToolNix" (D82: shown, never parsed).
    const outcome =
      job.state === "failed"
        ? `${job.title} failed`
        : job.state === "cancelled"
          ? `${job.title} cancelled`
          : `${job.title} interrupted`;
    return (
      <div
        role="alert"
        className="flex items-start gap-2.5 rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm"
      >
        <CircleAlert className="mt-0.5 h-4 w-4 shrink-0 text-destructive" aria-hidden />
        <span className="flex min-w-0 flex-col gap-0.5">
          <span className="font-semibold">{outcome}</span>
          {(job.error ?? job.message) && (
            <span className="select-text text-muted-foreground">{job.error ?? job.message}</span>
          )}
        </span>
        {pkg.installable && (
          <Button size="sm" variant="outline" className="ml-auto shrink-0" onClick={() => onRetry(job.job)}>
            <RotateCcw aria-hidden />
            Retry
          </Button>
        )}
        {job.error && <CopyButton text={job.error} className={pkg.installable ? undefined : "ml-auto"} />}
      </div>
    );
  }

  if (!pkg.installable) return null;
  if (pkg.ready && update !== null) {
    return (
      <div className="flex items-center gap-2 text-sm">
        <Button size="sm" onClick={() => onUpdate(pkg.package)}>
          <CloudDownload aria-hidden />
          Update to {update}
        </Button>
        <span className="text-muted-foreground">
          The current version stays until the new one works.
        </span>
      </div>
    );
  }
  return (
    <div>
      <Button size="sm" onClick={() => onInstall(pkg.package)}>
        <Download aria-hidden />
        Install {pkg.displayName}
      </Button>
    </div>
  );
}

/**
 * An optional program, 7-Zip (D61) or mpv (D64): Muxo does not install it; missing it is no
 * fault, so it says "Not installed" and where to get it, without a warning.
 */
export function OptionalToolCard({ tool }: { tool: OptionalToolStatus_Serialize }) {
  return (
    <div className="flex flex-col gap-1.5">
      <p className="text-xs text-muted-foreground">
        {tool.purpose}. Optional{tool.hint ? ` – ${tool.hint}` : "."}
      </p>
      <div role="table" aria-label={`${tool.displayName} program`} className="text-sm">
        <ProgramRow program={{ name: tool.displayName, state: tool.state }} optional />
      </div>
    </div>
  );
}

function ProgramRow({ program, optional = false }: { program: ProgramStatus_Serialize; optional?: boolean }) {
  const { state } = program;
  return (
    <div role="row" className="grid grid-cols-[8rem_7rem_6rem_1fr] items-start gap-3 border-b py-1.5 last:border-b-0">
      <span role="cell" className="font-medium">
        {program.name}
      </span>
      <span role="cell">
        {state.kind === "found" && (
          <span className="flex items-center gap-1.5 text-success">
            <CircleCheck className="h-3.5 w-3.5 shrink-0" aria-hidden />
            Found
          </span>
        )}
        {state.kind === "missing" &&
          (optional ? (
            <span className="flex items-center gap-1.5 text-muted-foreground">
              <CircleX className="h-3.5 w-3.5 shrink-0" aria-hidden />
              Not installed
            </span>
          ) : (
            <span className="flex items-center gap-1.5 text-destructive">
              <CircleX className="h-3.5 w-3.5 shrink-0" aria-hidden />
              Missing
            </span>
          ))}
        {state.kind === "broken" && (
          <span className="flex items-center gap-1.5 text-destructive">
            <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
            Does not run
          </span>
        )}
      </span>
      <span role="cell" className="tabular-nums">
        {state.kind === "found" ? (state.version ?? "unknown") : "–"}
      </span>
      <span role="cell" className="flex min-w-0 flex-col gap-0.5">
        {state.kind === "found" && (
          <>
            <span className="truncate select-text" title={state.path}>
              {state.path}
            </span>
            <span className="text-xs text-muted-foreground">{SOURCE_LABELS[state.source]}</span>
          </>
        )}
        {state.kind === "broken" && (
          <>
            <span className="truncate select-text" title={state.path}>
              {state.path}
            </span>
            <span className="select-text text-xs text-destructive">{state.error}</span>
          </>
        )}
        {state.kind === "missing" && <span className="text-muted-foreground">–</span>}
      </span>
    </div>
  );
}
