import { useState } from "react";
import { RefreshCw, Trash2 } from "lucide-react";
import { CopyButton } from "@/components/copy-button";
import { Button } from "@/components/ui/button";
import { FilterChip, Pill } from "@/components/ui/chip";
import { clearUsage, readUsage } from "@/hooks/use-usage-tracking";
import { flowMatrix, rankedUses, type UsageStore } from "@/lib/usage";

const HEAD = "sticky top-0 border-b bg-card px-2 py-2 text-left text-2xs font-semibold uppercase tracking-wider text-muted-foreground";

/**
 * The tab "Usage" of the development build (W2, D211): which controls were used how often, as a
 * table with a heat bar, and how often the user went from one tab to another. The heat uses
 * `primary` at rising strength, which every colour scheme sets (G26), not the fixed `chart-*`.
 */
export function UsageView({ tabs }: { tabs: { id: string; label: string }[] }) {
  const [store, setStore] = useState<UsageStore>(() => readUsage());
  const [shown, setShown] = useState<string | null>(null);
  const uses = rankedUses(store, shown);
  const total = Object.values(store.entries).reduce((sum, e) => sum + e.count, 0);
  const ids = tabs.map((t) => t.id);
  const flows = flowMatrix(store, ids);
  const topFlow = Math.max(1, ...flows.flat());
  const countOn = (tab: string) => Object.values(store.entries).filter((e) => e.tab === tab).reduce((s, e) => s + e.count, 0);

  return (
    <div className="flex flex-col gap-5 p-5">
      <div className="flex flex-wrap items-baseline gap-x-3 gap-y-1">
        <h2 className="text-xl font-bold">Usage</h2>
        <span className="text-sm text-muted-foreground">
          Development build only · {total} uses since {new Date(store.since).toLocaleString()} · kept on this PC, never
          sent
        </span>
        <span className="ml-auto flex items-center gap-1">
          <Button size="sm" variant="ghost" onClick={() => setStore(readUsage())}>
            <RefreshCw aria-hidden />
            Refresh
          </Button>
          <CopyButton text={JSON.stringify(store, null, 2)} label="Copy the usage as JSON" />
          <Button
            size="sm"
            variant="ghost"
            onClick={() => {
              clearUsage();
              setStore(readUsage());
            }}
          >
            <Trash2 aria-hidden />
            Start anew
          </Button>
        </span>
      </div>

      <div role="group" aria-label="Show the uses of" className="flex flex-wrap gap-1">
        <FilterChip active={shown === null} count={total} onClick={() => setShown(null)}>
          All tabs
        </FilterChip>
        {tabs.map((t) => (
          <FilterChip key={t.id} active={shown === t.id} count={countOn(t.id)} onClick={() => setShown(t.id)}>
            {t.label}
          </FilterChip>
        ))}
      </div>

      {uses.length === 0 ? (
        <p className="text-sm text-muted-foreground">Nothing used yet. Use Muxo, then come back and refresh.</p>
      ) : (
        <div className="max-h-[60vh] overflow-auto rounded-lg border">
          <table className="w-full text-sm">
            <thead>
              <tr>
                <th className={HEAD}>Control</th>
                <th className={HEAD}>Tab</th>
                <th className={HEAD}>How</th>
                <th className={`${HEAD} text-right`}>Uses</th>
                <th className={`${HEAD} w-48`}>Heat</th>
              </tr>
            </thead>
            <tbody>
              {uses.map((e) => (
                <tr key={`${e.tab}\n${e.way}\n${e.label}`} className="border-b">
                  <td className="px-2 py-1.5 select-text">{e.label}</td>
                  <td className="px-2 py-1.5 text-muted-foreground">{tabs.find((t) => t.id === e.tab)?.label ?? e.tab}</td>
                  <td className="px-2 py-1.5">
                    <Pill>{e.way}</Pill>
                  </td>
                  <td className="px-2 py-1.5 text-right tabular-nums">{e.count}</td>
                  <td className="px-2 py-1.5">
                    <span className="block h-2 rounded-sm bg-muted">
                      <span className="block h-2 rounded-sm bg-primary" style={{ width: `${Math.round(e.heat * 100)}%` }} />
                    </span>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      <section className="flex flex-col gap-2">
        <h3 className="text-base font-semibold">Moves between tabs</h3>
        <table className="w-fit text-sm" aria-label="Moves between tabs: from the row to the column">
          <thead>
            <tr>
              <th className={HEAD}>From ↓ to →</th>
              {tabs.map((t) => (
                <th key={t.id} className={HEAD}>
                  {t.label}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {tabs.map((from, row) => (
              <tr key={from.id} className="border-b">
                <th scope="row" className="px-2 py-1.5 text-left font-medium">
                  {from.label}
                </th>
                {flows[row].map((count, column) => (
                  <td key={ids[column]} className="relative px-2 py-1.5 text-center tabular-nums">
                    {/* The tint shows the share of the most frequent move; the number says it. */}
                    <span
                      aria-hidden
                      className="absolute inset-0.5 rounded-sm bg-primary"
                      style={{ opacity: count === 0 ? 0 : 0.1 + (0.5 * count) / topFlow }}
                    />
                    <span className="relative">{row === column ? "–" : count}</span>
                  </td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      </section>
    </div>
  );
}
