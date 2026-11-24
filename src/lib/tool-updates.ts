import type { PackageStatus_Serialize, ToolUpdate_Serialize } from "@/bindings";

/**
 * Updates of the tools Muxo installs (D67): what a check found, against what is there now. A check
 * goes to the internet, so it runs only when the user asks.
 */

/** The version found of the package's first program, if any. */
export function installedVersion(pkg: PackageStatus_Serialize): string | null {
  const state = pkg.programs[0]?.state;
  return state?.kind === "found" ? state.version : null;
}

/**
 * The version to update `pkg` to, or null: a newer release was found and the package does not
 * have it yet (after an update the check's answer is stale, the status is not).
 */
export function pendingUpdate(pkg: PackageStatus_Serialize, updates: ToolUpdate_Serialize[] | null): string | null {
  const update = updates?.find((u) => u.package === pkg.package);
  if (!update?.newer || update.latest === null || !pkg.installable) return null;
  return installedVersion(pkg) === update.latest ? null : update.latest;
}

/** One line about the check: how many updates, or that all is current, and which checks failed. */
export function describeUpdateCheck(
  updates: ToolUpdate_Serialize[],
  packages: PackageStatus_Serialize[],
): string {
  const pending = packages.filter((pkg) => pendingUpdate(pkg, updates) !== null).map((pkg) => pkg.displayName);
  const failed = updates
    .filter((u) => u.error !== null)
    .map((u) => packages.find((pkg) => pkg.package === u.package)?.displayName ?? u.package);
  const parts = [pending.length === 0 ? "Everything is up to date." : `Updates available: ${pending.join(", ")}.`];
  if (failed.length > 0) parts.push(`Could not check: ${failed.join(", ")}.`);
  return parts.join(" ");
}
