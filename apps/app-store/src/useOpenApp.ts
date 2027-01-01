// Opening an installed app: the controller of the Open button (T3034; kit/docs/app-structure.md).
// A design over sample data: Software runs in a sandbox and cannot start an app yet, and the apps
// service does not say which apps have a window. Until it can do both, this offers nothing.
import { controller } from "@rouge-kit/react";

export interface OpenAppController {
  /** `open`: it has a window to open. `noWindow`: the system says it has none. `unknown`: the
   *  system can't tell, or can't start it for us. */
  readonly availability: "open" | "noWindow" | "unknown";
  /** `failed`: the system could not start it. `unanswered`: it was asked and nothing came back in
   *  time, so it may still open. An app that did open is `idle` again. */
  readonly status: "idle" | "opening" | "failed" | "unanswered";
  /** Starts the app, or brings the window of the running one forward. Call it first in a press's
   *  handler: the press is what lets the window come in front. */
  readonly open: () => void;
}

export const useOpenApp = controller(function useOpenApp(_id: string): OpenAppController {
  return { availability: "unknown", status: "idle", open: () => {} };
});
