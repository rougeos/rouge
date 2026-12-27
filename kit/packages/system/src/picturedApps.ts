// The apps whose windows may be kept as pictures for the next start (T426;
// docs/proposals/hidden-from-captures.md, "Which apps have no kept picture"), for the desktop's program
// and nothing else: an entry of its own, `@rouge-kit/system/pictured-apps`, so that no other app comes
// across it. No log line says which they are, or that an app is not among them.
import type { HelperSource } from "./sources.ts";

function readPicturedApps(json: unknown): ReadonlySet<string> {
  return new Set(Array.isArray(json) ? json.filter((id): id is string => typeof id === "string") : []);
}

/** Their ids, as in `apps.names`. Unknown until every folder of launcher files was read once. */
export const picturedApps: HelperSource<ReadonlySet<string>> = { family: "apps", name: "apps.pictured", read: readPicturedApps, isOnDemand: true };
