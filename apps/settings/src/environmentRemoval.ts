// T3041. What removing an environment takes, as far as Settings can tell. The service stops it,
// deletes its store (what was installed and saved inside it), and takes it out of every link. The
// folders are the person's and are not touched. A link to several environments runs its commands in
// the next one (D457).
import type { SettingsEnvironment } from "./useEnvironments.ts";
import type { EnvironmentLinksController } from "./useEnvironmentLinks.ts";

export interface RemovedApp {
  readonly name: string;
  /** Where its commands run from now on, where they ran in this one and it is linked elsewhere. */
  readonly next: string | undefined;
}

export interface Removal {
  /** The folders' names as the page shows them, or their paths where two share a name. */
  readonly folders: readonly string[];
  readonly shells: number;
  readonly isRunning: boolean;
  /** Undefined while the links cannot be read. */
  readonly apps: readonly RemovedApp[] | undefined;
  /** A linked app not known to be closed keeps the folders until it quits. */
  readonly hasOpenApp: boolean;
}

export function whatRemoves(
  environment: SettingsEnvironment,
  status: EnvironmentLinksController["status"],
  apps: EnvironmentLinksController["apps"],
  environments: EnvironmentLinksController["environments"],
): Removal {
  const names = environment.folders.map((folder) => folder.slice(folder.lastIndexOf("/") + 1));
  const linked = apps.filter((app) => app.linked.includes(environment.id));
  return {
    folders: new Set(names).size === names.length ? names : environment.folders,
    shells: environment.sessions.length,
    isRunning: environment.state === "running",
    apps:
      status === "ready"
        ? linked.map((app) => ({
            name: app.name,
            next:
              app.linked[0] === environment.id
                ? environments.find((one) => one.id === app.linked[1])?.name
                : undefined,
          }))
        : status === "unsupported"
          ? []
          : undefined,
    hasOpenApp: status === "ready" && linked.some((app) => app.isRunning !== false),
  };
}
