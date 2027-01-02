// The installed apps' names and icons as the desktop shows them (T2850): `apps.names`, and the last row of
// an app that is removed while it has a window, until its last window closes. For what says of an open app
// who it is: never for a list of apps to start, which takes `apps.names` itself.
//
// Kept for the life of the process from its first use, so that a part of the desktop that comes later (the
// bar of a second screen) has what was there before the removal. An app removed before the desktop started
// is not known.
import { watchApps, type ToldApps } from "@rouge-kit/shell-feed";
import { apps, current, watch, type AppNames, type SystemValue } from "@rouge-kit/system";

//
// The store.
//

const listeners = new Set<() => void>();
let told: ToldApps | undefined;
let shown: SystemValue<AppNames> | undefined;
/** The last value shown, also over a moment in which the source is not known. */
let last: AppNames | undefined;
/** What `shown` was made from. */
let from: { readonly read: SystemValue<AppNames>; readonly open: string } | undefined;

/** The apps with a window, and the packages of those that are entries of one. */
const withWindows = (): string[] => (told?.apps ?? []).filter(app => app.windows > 0).flatMap(({ id, of }) => (of === undefined ? [id] : [id, of]));

function makeAgain(): void {
  const read = current(apps.names);
  const open = withWindows().sort();
  const key = open.join("\0");
  // The same value is the same object: a part draws again only for another.
  if (from?.read === read && from.open === key) {
    return;
  }
  from = { read, open: key };
  if (read.kind === "value") {
    last = keepOpenNames(last, read.value, open);
    shown = last === read.value ? read : { kind: "value", value: last };
  } else {
    shown = read;
  }
  listeners.forEach(listener => listener());
}

function begin(): void {
  if (shown !== undefined) {
    return;
  }
  watch(apps.names, makeAgain);
  told = watchApps(next => {
    told = next;
    makeAgain();
  }).now;
  makeAgain();
}

/** As `watch` of a source; returns the way to stop. */
export function watchInstalledNames(listener: () => void): () => void {
  begin();
  listeners.add(listener);
  return () => void listeners.delete(listener);
}

/** As `current` of a source. */
export function currentInstalledNames(): SystemValue<AppNames> {
  begin();
  return shown!;
}

//
// What is kept.
//

/** `now`, and of each app in `open` what `before` has and `now` lacks. One that is no longer installed is
 *  as `before` had it whole: a declaration of the image may still name it, without its icon. One that is
 *  installed again is as `now` says. `now` itself where nothing is kept. */
export function keepOpenNames(before: AppNames | undefined, now: AppNames, open: readonly string[]): AppNames {
  if (before === undefined) {
    return now;
  }
  let kept: { apps: Map<string, unknown>; names: Map<string, unknown>; icons: Map<string, unknown> } | undefined;
  for (const id of open) {
    const isRemoved = before.apps.has(id) && !now.apps.has(id);
    for (const part of ["apps", "names", "icons"] as const) {
      const was = before[part].get(id);
      if (was !== undefined && (isRemoved || !now[part].has(id))) {
        kept ??= { apps: new Map(now.apps), names: new Map(now.names), icons: new Map(now.icons) };
        kept[part].set(id, was);
      }
    }
  }
  return kept === undefined ? now : { ...now, ...(kept as Pick<AppNames, "apps" | "names" | "icons">) };
}
