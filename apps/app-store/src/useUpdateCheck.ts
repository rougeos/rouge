// Asking every source for new versions at once: the controller of Check for Updates (T2982;
// kit/docs/app-structure.md). A design over sample data: until it is connected to the apps
// service's Refresh, this offers nothing.
import { controller } from "@rouge-kit/react";

export interface UpdateCheckController {
  /** What came of the last press. `recent`: the sources were asked a few minutes ago and were not
   *  asked again. `unreachable`: a source did not answer. */
  readonly status: "idle" | "checking" | "found" | "current" | "recent" | "offline" | "unreachable";
  /** When every source last answered, in milliseconds since 1970. */
  readonly checkedAt: number | undefined;
  /** Undefined where the command can't be offered. */
  readonly check: (() => void) | undefined;
}

export const useUpdateCheck = controller(function useUpdateCheck(): UpdateCheckController {
  return { status: "idle", checkedAt: undefined, check: undefined };
});
