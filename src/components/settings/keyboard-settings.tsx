import { Fragment } from "react";
import { SHORTCUT_OVERVIEW, type OverviewLine } from "@/lib/shortcuts";
import { cn } from "@/lib/utils";
import { SettingsSection } from "./settings-form";

/** Settings › Keyboard (Inventar 11.5, D32): every shortcut, from the same list the keys use. */
export function KeyboardSettings() {
  return (
    <div className="flex flex-col gap-6">
      {SHORTCUT_OVERVIEW.map((group) => (
        <SettingsSection key={group.area} title={group.area}>
          <KeyLines lines={group.lines} className="py-3" />
        </SettingsSection>
      ))}
    </div>
  );
}

/** Lines of keys and what they do; also the legend of the Audio sync tab (D147). */
export function KeyLines({ lines, className }: { lines: readonly OverviewLine[]; className?: string }) {
  return (
    <dl className={cn("grid grid-cols-[minmax(9rem,auto)_1fr] gap-x-6 gap-y-2 text-sm", className)}>
      {lines.map((line) => (
        <Fragment key={line.description}>
          <dt className="flex flex-wrap items-center gap-1">
            {line.keys.map((combo, i) => (
              <span key={combo.join("+")} className="flex items-center gap-1">
                {i > 0 && <span className="text-xs text-muted-foreground">or</span>}
                {combo.map((part, j) => (
                  <Fragment key={part}>
                    {j > 0 && <span className="text-xs text-muted-foreground">+</span>}
                    <kbd className="rounded-sm border bg-muted px-1.5 py-0.5 font-mono text-xs">{part}</kbd>
                  </Fragment>
                ))}
              </span>
            ))}
          </dt>
          <dd className="text-muted-foreground">{line.description}</dd>
        </Fragment>
      ))}
    </dl>
  );
}
