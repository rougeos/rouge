// Apps that are left with neither a window nor an icon, in the desktop's program (T486): the rules
// (letGoOfLeft.ts) with the feed, the apps' starts, their icons and their work.
//
// A trial for now: none is ended. The log has which would be, and how long one was without that has a window
// again, by the app's id and the start alone.
import { log } from "@rouge-kit/react";
import { watchApps } from "@rouge-kit/shell-feed";
import { apps, current, loginSession, statusIcons, watch, type AppRun, type Source } from "@rouge-kit/system";
import { letGoOfLeft } from "./letGoOfLeft.ts";

function valueOf<T>(source: Source<T>): T | undefined {
  const read = current(source);
  return read.kind === "value" ? read.value : undefined;
}

const nameOf = ({ id, start }: AppRun): string => `${id} (start ${start})`;

export const watchLeftApps = (): void => {
  const look = letGoOfLeft({
    seen: () => ({ told, runs: valueOf(apps.runs), icons: valueOf(statusIcons.items) }),
    // The compositor's clock.
    now: () => Number(process.hrtime.bigint() / 1_000_000n),
    after: (ms, then) => {
      const timer = setTimeout(then, ms);
      return () => clearTimeout(timer);
    },
    watchWork: (listener) => {
      const tell = () => {
        const work = current(loginSession.unfinishedWork);
        // (With no login service there is nobody to say that work is under way.)
        listener(work.kind === "unknown" ? undefined : new Set(work.kind === "value" ? work.value.apps.map(({ app }) => app) : []));
      };
      const stop = watch(loginSession.unfinishedWork, tell);
      tell();
      return stop;
    },
    letGo: (run) => log(`[left] ${nameOf(run)} has neither a window nor an icon: it would be ended now`),
    isBack: (run, ms) => log(`[left] ${nameOf(run)} is seen again after ${(ms / 1000).toFixed(1)} s`),
  });
  let told = watchApps((next) => {
    told = next;
    look();
  }).now;
  watch(apps.runs, look);
  watch(statusIcons.items, look);
  look();
};
