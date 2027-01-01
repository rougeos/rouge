// T2987. What Settings says of an environment that is not ready yet: only what the service reports.
import { formatSize, t } from "@rouge-kit/intl";
import type { EnvironmentSetup } from "@rouge-kit/system/environments";

/** Held back on a connection with a data limit. Kit gives `isMetered` from desktop 89. */
export function isHeld(setup: EnvironmentSetup) {
  return setup.kind === "waiting" && "isMetered" in setup && setup.isMetered === true;
}

/** How far a download is. The total is of the parts known so far, and is not there until the service
 *  gives one. */
export function downloadedSize(received: number | undefined, total: number | undefined) {
  if (received === undefined) {
    return undefined;
  }
  const done = formatSize(received);
  if (total === undefined) {
    return t`${done} downloaded`;
  }
  const size = formatSize(total);
  return t`${done} of about ${size}`;
}

/** The line of the list of environments, or nothing where there is nothing to say. */
export function setupSummary(setup: EnvironmentSetup) {
  if (setup.kind === "fetching") {
    const size = downloadedSize(setup.received, setup.total);
    return size === undefined ? t`Downloading…` : t`Downloading… ${size}`;
  }
  if (setup.kind === "failed") {
    return t`Download failed`;
  }
  return isHeld(setup) ? t`Download on hold` : undefined;
}
