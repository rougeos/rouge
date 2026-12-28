// Ends an app that the person said to end (T662; docs/proposals/app-states.md, "Force Quit").
import { watch, write, type WriteResult } from "./family.ts";
import { apps } from "./sources.ts";

/** Ends one start of an app (`AppRun.start`), and no other: not a later one of the same app. The
 *  service manager is asked to stop it, and does not start it again; what is left after 2 s is
 *  killed. `done` once it is over, and `refused` if it does not end. The person loses what the app
 *  had not saved: this is for their own word alone. It is seen through even if this app ends
 *  meanwhile. */
export const forceQuit = (start: string): Promise<WriteResult> => end({ end: start });

/** The same for one that no person ends: it has 30 s to go by itself. For the desktop, of an app that is
 *  left with neither a window nor an icon and has no work under way (T486). */
export const askToLeave = (start: string): Promise<WriteResult> => end({ leave: start });

async function end(word: { readonly end: string } | { readonly leave: string }): Promise<WriteResult> {
  // The helper runs while its source is watched.
  const unwatch = watch(apps.runs, () => {});
  try {
    return await write(apps.runs, word);
  } finally {
    unwatch();
  }
}
