// T3041. What removing an environment takes, as far as Settings can tell. The service stops it,
// deletes its store (what was installed and saved inside it), and takes it out of every link. The
// folders are the person's and are not touched. README.md says what the question leaves out.
import type { DevelopmentEnvironment } from "@rouge-kit/system/environments";
import type { EnvironmentLinksController } from "./useEnvironmentLinks.ts";

export interface Removal {
  /** The folders' names as the page shows them, or their paths where two share a name. */
  readonly folders: readonly string[];
  readonly shells: number;
  readonly isRunning: boolean;
  /** The linked apps' names. Undefined while the links cannot be read. */
  readonly apps: readonly string[] | undefined;
}

export function whatRemoves(
  environment: DevelopmentEnvironment,
  status: EnvironmentLinksController["status"],
  apps: EnvironmentLinksController["apps"],
): Removal {
  const names = environment.folders.map((folder) => folder.slice(folder.lastIndexOf("/") + 1));
  return {
    folders: new Set(names).size === names.length ? names : environment.folders,
    shells: environment.sessions.length,
    isRunning: environment.state === "running",
    apps:
      status === "ready"
        ? apps.filter((app) => app.linked.includes(environment.id)).map((app) => app.name)
        : status === "unsupported"
          ? []
          : undefined,
  };
}
