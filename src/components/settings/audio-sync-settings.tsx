import { CircleAlert, LoaderCircle } from "lucide-react";
import { commands } from "@/bindings";
import { useBackendValue } from "@/hooks/use-backend-value";
import { SettingRow, SettingsSection } from "./settings-form";
import { DecimalField } from "./sync-settings";

/** The bounds of the kept decoded audio, as `audio_align::DECODED_LIMIT_*` (D153). */
const DECODED_LIMIT_DEFAULT_GB = 20;
const DECODED_LIMIT_MIN_GB = 1;
const DECODED_LIMIT_MAX_GB = 500;

/** Settings › Audio sync (D153): how much of the audio the measurements decoded (and kept to hear, D155) is kept. */
export function AudioSyncSettings() {
  const limit = useBackendValue(commands.decodedAudioLimit, "The size of the decoded audio");
  if (limit.value === null) {
    return limit.error ? (
      <ErrorLine message={limit.error} />
    ) : (
      <p className="flex items-center gap-2 text-sm text-muted-foreground">
        <LoaderCircle className="h-4 w-4 animate-spin text-primary" aria-hidden />
        Loading…
      </p>
    );
  }
  const gb = limit.value;
  const save = (next: number) => void limit.save(() => commands.setDecodedAudioLimit(next));
  return (
    <div className="flex flex-col gap-6">
      {limit.error && <ErrorLine message={limit.error} />}
      <SettingsSection title="Decoded audio">
        <SettingRow
          name="Largest size (GB)"
          hint="The tracks a measurement decoded, for the waveforms and to hear them: about 0.6 GB per episode of 45 minutes (two tracks, each kept to measure and to hear). They stay across restarts; when they grow beyond this, the least recently used go first, at the next measurement."
          disabled={limit.busy}
          onReset={gb === DECODED_LIMIT_DEFAULT_GB ? null : () => save(DECODED_LIMIT_DEFAULT_GB)}
        >
          <DecimalField
            key={String(gb)}
            value={gb}
            min={DECODED_LIMIT_MIN_GB}
            max={DECODED_LIMIT_MAX_GB}
            label="Largest size of decoded audio in GB"
            disabled={limit.busy}
            onCommit={(n) => save(Math.round(n))}
          />
        </SettingRow>
      </SettingsSection>
    </div>
  );
}

function ErrorLine({ message }: { message: string }) {
  return (
    <p role="alert" className="flex items-start gap-1.5 text-sm text-destructive">
      <CircleAlert className="mt-0.5 h-4 w-4 shrink-0" aria-hidden />
      <span className="select-text">{message}</span>
    </p>
  );
}
