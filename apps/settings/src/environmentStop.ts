// T3016. What stopping an environment ends, as far as Settings can tell: its shells, and the linked
// apps that are open and run their commands there (the first environment of a link, D457). It asks
// before every stop: the service wants a restart where something is there that Settings cannot name
// (T2986), such as a server left in the background.
import type { SettingsEnvironment } from "./useEnvironments.ts";
import type { EnvironmentLinksController } from "./useEnvironmentLinks.ts";

export interface Ending {
  readonly shells: number;
  /** Their names. Undefined while the links cannot be read. */
  readonly apps: readonly string[] | undefined;
}

export function whatStops(
  environment: SettingsEnvironment,
  status: EnvironmentLinksController["status"],
  apps: EnvironmentLinksController["apps"],
): Ending {
  return {
    shells: environment.sessions.length,
    // A system with no links has none to end. An app not known to be closed counts as open.
    apps:
      status === "ready"
        ? apps
            .filter((app) => app.linked[0] === environment.id && app.isRunning !== false)
            .map((app) => app.name)
        : status === "unsupported"
          ? []
          : undefined,
  };
}
