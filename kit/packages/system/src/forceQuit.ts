// Ends an app that the person said to end (T662; docs/proposals/app-states.md, "Force Quit").
import { watch, write, type WriteResult } from "./family.ts";
import { apps } from "./sources.ts";

/** Ends one start of an app (`AppRun.start`), and no other: not a later one of the same app. The
 *  service manager is asked to stop it, and does not start it again; what is left after 2 s is
 *  killed. `done` once it is over, and `refused` if it does not end. The person loses what the app
 *  had not saved: this is for their own word alone. It is seen through even if this app ends
 *  meanwhile. */
export async function forceQuit(start: string): Promise<WriteResult> {
  // The helper runs while its source is watched.
  const unwatch = watch(apps.runs, () => {});
  try {
    return await write(apps.runs, start);
  } finally {
    unwatch();
  }
}
