// The apps that the person's press is starting and that have not answered yet. The program's own
// start of the last session's apps (desktop/apps/shell, startAppsAgain.ts) takes that answer instead of
// starting such an app a second time: until its unit is seen, nothing else says that it is coming.
//
// An answer that the app was not started is told on: how each app is (@rouge-kit/shell-app-states) says
// it to the person, wherever they pressed.
import type { StartResult } from "@rouge-kit/apps";

/** The answers that say so. With no answer in time it may still open, and one that is no longer
 *  installed has no place to say it. */
const NOT_STARTED: ReadonlySet<StartResult["kind"]> = new Set(["refused", "startFailed"] as const);

const underWay = new Map<string, Promise<StartResult>>();
const listeners = new Set<(appId: string) => void>();

/** Notes what `startApp` gave for a press. */
export function noteStart(appId: string, started: Promise<StartResult>): void {
  underWay.set(appId, started);
  const over = (isFailed: boolean) => {
    // Of two presses the later one's answer counts.
    if (underWay.get(appId) === started) {
      underWay.delete(appId);
      if (isFailed) {
        listeners.forEach(listener => listener(appId));
      }
    }
  };
  started.then(({ kind }) => over(NOT_STARTED.has(kind)), () => over(true));
}

export const startUnderWay = (appId: string): Promise<StartResult> | undefined => underWay.get(appId);

/** Each app from now on that a press asked for and that was not started; returns the way to stop. */
export function watchFailedStarts(listener: (appId: string) => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}
