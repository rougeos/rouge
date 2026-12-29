// The desktop's program starts the apps of the last session that the compositor says to start
// (T426, T1806): the rules (restoreStarts.ts) with the feed, `startApp` and the apps' runs.
import { startApp } from "@rouge-kit/apps";
import { log } from "@rouge-kit/react";
import { sayOfApp, watchAppsToStart } from "@rouge-kit/shell-feed";
import { startUnderWay } from "@rouge-kit/shell-launcher/starts";
import { apps, current, watch } from "@rouge-kit/system";
import { restoreStarts } from "./restoreStarts.ts";

export const startAppsAgain = (): void => {
  const listed = restoreStarts({
    // One that the person's press is starting just now is not started again: its answer serves.
    start: (id, isRunning) => (startUnderWay(id) ?? startApp(id, { isWithoutPress: true, isAlreadyRunning: isRunning })).then(result => result.kind),
    say: sayOfApp,
    log,
    watchRuns: onChange => {
      const stop = watch(apps.runs, onChange);
      return { now: () => current(apps.runs), stop };
    },
    after: (ms, then) => {
      const timer = setTimeout(then, ms);
      return () => clearTimeout(timer);
    },
  });
  listed(watchAppsToStart(listed).now);
};
