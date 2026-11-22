import { useEffect, useState } from "react";
import { commands } from "@/bindings";

/** The app's version for the header; null until known or without a backend. */
export function useAppVersion(): string | null {
  const [version, setVersion] = useState<string | null>(null);
  useEffect(() => {
    let active = true;
    commands
      .appInfo()
      .then((result) => {
        if (active && result.status === "ok") setVersion(result.data.version);
      })
      // The version is only informative; the file list reports a missing backend itself.
      .catch(() => {});
    return () => {
      active = false;
    };
  }, []);
  return version;
}
