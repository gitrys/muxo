import { CircleAlert, CircleCheck, FolderOpen, LoaderCircle, Search } from "lucide-react";
import type { PackageStatus_Serialize } from "@/bindings";
import { Button } from "@/components/ui/button";
import { OptionalToolCard, ProgramTable } from "@/components/tools-panel";
import type { useTools } from "@/hooks/use-tools";
import { SettingRow, SettingsSection } from "./settings-form";

type Tools = ReturnType<typeof useTools>;

/**
 * Settings › Tools (D30): per package the folder Muxo takes its programs from, or the automatic
 * search, with the state of each program. Each change is saved and checked at once.
 */
export function ToolsSettings({ tools }: { tools: Tools }) {
  if (tools.status === null) {
    return tools.error ? (
      <p role="alert" className="flex items-center gap-1.5 text-sm text-destructive">
        <CircleAlert className="h-4 w-4 shrink-0" aria-hidden />
        {tools.error}
      </p>
    ) : (
      <p className="flex items-center gap-2 text-sm text-muted-foreground">
        <LoaderCircle className="h-4 w-4 animate-spin text-primary" aria-hidden />
        Checking the tools…
      </p>
    );
  }
  return (
    <div className="flex flex-col gap-6">
      {tools.status.packages.map((pkg) => (
        <PackageSettings key={pkg.package} pkg={pkg} tools={tools} />
      ))}
      <SettingsSection title={`${tools.status.sevenZip.displayName} (optional)`}>
        <SettingRow name="Status" stacked>
          <OptionalToolCard tool={tools.status.sevenZip} />
        </SettingRow>
      </SettingsSection>
    </div>
  );
}

function PackageSettings({ pkg, tools }: { pkg: PackageStatus_Serialize; tools: Tools }) {
  const saving = tools.savingFolder === pkg.package;
  const error = tools.folderError?.package === pkg.package ? tools.folderError.message : null;
  return (
    <SettingsSection title={pkg.displayName}>
      <SettingRow
        name="Folder"
        hint={`Muxo takes the ${pkg.displayName} programs only from this folder. Without one, it looks in the tools folder next to Muxo, then on the PATH.`}
        stacked
      >
        <div className="flex flex-wrap items-center gap-2">
          <span className="min-w-0 max-w-full truncate text-sm" title={pkg.folder ?? undefined}>
            {pkg.folder ?? <span className="italic text-muted-foreground">Automatic search</span>}
          </span>
          <Button
            size="sm"
            variant="outline"
            disabled={saving}
            onClick={() => void tools.chooseFolder(pkg.package, pkg.displayName)}
          >
            <FolderOpen aria-hidden />
            {saving ? "Checking…" : "Choose folder…"}
          </Button>
          {pkg.folder !== null && (
            <Button size="sm" variant="ghost" disabled={saving} onClick={() => void tools.searchAutomatically(pkg.package)}>
              <Search aria-hidden />
              Use automatic search
            </Button>
          )}
        </div>
        {error && (
          <p role="alert" className="flex items-start gap-1.5 text-xs text-destructive">
            <CircleAlert className="mt-0.5 h-3.5 w-3.5 shrink-0" aria-hidden />
            <span className="select-text">{error}</span>
          </p>
        )}
      </SettingRow>
      <SettingRow name="Status" hint={pkg.hint ?? undefined} stacked>
        {pkg.ready ? (
          <span className="flex items-center gap-1.5 text-xs text-success">
            <CircleCheck className="h-3.5 w-3.5" aria-hidden />
            Ready
          </span>
        ) : (
          <span className="flex items-center gap-1.5 text-xs text-destructive">
            <CircleAlert className="h-3.5 w-3.5" aria-hidden />
            Not complete
          </span>
        )}
        <ProgramTable pkg={pkg} />
      </SettingRow>
    </SettingsSection>
  );
}
