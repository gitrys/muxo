import { commands, type TmdbLimits } from "@/bindings";
import { useBackendValue } from "./use-backend-value";

/**
 * How long TMDB answers are cached and how fast Muxo asks (D30): the saved limits, the defaults
 * for Reset, and saving (the backend checks the ranges). `save` resolves to true when taken.
 */
export function useTmdbLimits() {
  const saved = useBackendValue(commands.tmdbLimits, "The TMDB limits");
  const defaults = useBackendValue(commands.defaultTmdbLimits, "The default TMDB limits");
  return {
    saved: saved.value,
    defaults: defaults.value,
    error: saved.error ?? defaults.error,
    busy: saved.busy,
    save: (limits: TmdbLimits) => saved.save(() => commands.setTmdbLimits(limits)),
  };
}
