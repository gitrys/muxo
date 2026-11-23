import { Moon, Sun } from "lucide-react";
import { Button } from "@/components/ui/button";
import type { useAppearance } from "@/hooks/use-appearance";

/**
 * The header's light/dark switch (D49): shows what a click switches to and saves it like the
 * theme under Settings › Appearance, where "System" stays.
 */
export function ThemeToggle({ appearance }: { appearance: ReturnType<typeof useAppearance> }) {
  const label = appearance.dark ? "Switch to light mode" : "Switch to dark mode";
  return (
    <Button
      size="icon-sm"
      variant="ghost"
      aria-label={label}
      title={label}
      // Until the setting is read there is nothing to save it into.
      disabled={appearance.appearance === null || appearance.busy}
      onClick={appearance.toggleDark}
    >
      {appearance.dark ? <Sun aria-hidden /> : <Moon aria-hidden />}
    </Button>
  );
}
