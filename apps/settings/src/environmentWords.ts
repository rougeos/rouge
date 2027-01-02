// Words that the list of environments, a page and its questions share (T3155).
import { formatSize, t, type Text } from "@rouge-kit/intl";
import type { DevelopmentEnvironment, SetupFailure } from "@rouge-kit/system/environments";
import type { EnvironmentLinksController } from "./useEnvironmentLinks.ts";

/** How far a download is. The total is of the parts known so far, and comes after the first bytes. */
export function downloadedSize(received: number | undefined, total: number | undefined) {
  if (received === undefined) {
    return undefined;
  }
  const done = formatSize(received);
  if (total === undefined) {
    return done;
  }
  const size = formatSize(total);
  return t`${done} of ${size}`;
}

/** Why a download failed, where the person can do something about it. */
export function failureReason(reason: SetupFailure): Text | undefined {
  return reason === "noNetwork"
    ? t`There’s no internet connection.`
    : reason === "diskFull"
      ? t`There isn’t enough space.`
      : undefined;
}

/** What ends when an environment stops: one sentence, or nothing where nothing is at work. */
export function whatStops(
  environment: DevelopmentEnvironment,
  apps: EnvironmentLinksController["apps"],
) {
  if (environment.state !== "running") {
    return undefined;
  }
  const hasTerminals = environment.sessions.length > 0;
  // Its commands run in the first environment of a link. One not known to be closed counts as open.
  const hasApps = apps.some((app) => app.linked[0] === environment.id && app.isRunning !== false);
  return hasTerminals && hasApps
    ? t.string`Its open terminals and the commands of linked apps will stop.`
    : hasTerminals
      ? t.string`Its open terminals will stop.`
      : hasApps
        ? t.string`The commands of linked apps will stop.`
        : t.string`The programs running in it will stop.`;
}
