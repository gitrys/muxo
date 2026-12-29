import { useState, type FormEvent } from "react";
import { CircleCheck, Info, KeyRound, Trash2 } from "lucide-react";
import { ErrorLine } from "@/components/error-line";
import { Button } from "@/components/ui/button";
import type { useServiceKey } from "@/hooks/use-service-key";
import { FIELD, SettingRow, SettingsSection } from "./settings-form";

/**
 * The API key of an online service (D71, D187): status, a field to enter a new one (the backend
 * checks it with the service before it is kept) and Remove. The same for every service.
 */
export function ServiceKeySection({
  id,
  service,
  none,
  hint,
  label,
}: {
  /** The anchor a link from elsewhere opens (`lib/navigation`). */
  id: string;
  service: Pick<ReturnType<typeof useServiceKey>, "status" | "error" | "busy" | "saveKey" | "removeKey">;
  /** What does not work without a key. */
  none: string;
  /** Where the key comes from. */
  hint: string;
  /** The field for screen readers ("SubDL API key"). */
  label: string;
}) {
  const [typed, setTyped] = useState("");
  const { status, busy } = service;
  const stateText = {
    none,
    saved: "Saved in the system keyring.",
    session: "Kept for this session only: there is no system keyring.",
  };

  const save = async (event: FormEvent) => {
    event.preventDefault();
    if (await service.saveKey(typed)) setTyped("");
  };

  return (
    <SettingsSection id={id} title="API key">
      <SettingRow name="Status" hint={status?.note ?? undefined}>
        {status === null ? (
          <span className="text-xs text-muted-foreground">Reading…</span>
        ) : (
          <span className="flex items-center gap-1.5 text-xs">
            {status.state === "none" ? (
              <Info className="h-3.5 w-3.5 shrink-0 text-muted-foreground" aria-hidden />
            ) : (
              <CircleCheck className="h-3.5 w-3.5 shrink-0 text-success" aria-hidden />
            )}
            {stateText[status.state]}
          </span>
        )}
      </SettingRow>
      <SettingRow name={status?.state === "none" ? "Key" : "New key"} hint={hint} stacked>
        <form onSubmit={(event) => void save(event)} className="flex flex-wrap items-center gap-2">
          <input
            type="password"
            autoComplete="off"
            spellCheck={false}
            aria-label={label}
            placeholder="Paste the key"
            className={`${FIELD} w-80`}
            disabled={busy}
            value={typed}
            onChange={(event) => setTyped(event.target.value)}
          />
          <Button type="submit" size="sm" disabled={busy || typed.trim() === ""}>
            <KeyRound aria-hidden />
            {busy ? "Checking…" : "Save"}
          </Button>
          {status !== null && status.state !== "none" && (
            <Button type="button" size="sm" variant="ghost" disabled={busy} onClick={() => void service.removeKey()}>
              <Trash2 aria-hidden />
              Remove key
            </Button>
          )}
        </form>
        {service.error && <ErrorLine message={service.error} copy />}
      </SettingRow>
    </SettingsSection>
  );
}
