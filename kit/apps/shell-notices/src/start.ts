// The notices of the running desktop: the table opened, the four sources of its own watched and the
// apps' fetched, once for the process, from the first part that asks. The rules are rules.ts's and the
// file store.ts's; here they are given what they need.
//
// Each source is watched from the start and none polls: a helper that wakes for a change, and the
// compositor's feed. What is said to a session is read once, then no longer watched, so that its
// helper ends.
import { mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { LiveDb, setDb } from "@rouge-kit/live-query";
import { log, openSqliteSync } from "@rouge-kit/react/platform";
import { watchDesktopArea, watchLocked } from "@rouge-kit/shell-feed";
import { apps, current, notices as said, power, storage, takeAppNotices, watch, type Source } from "@rouge-kit/system";
import { followAppNotices } from "./appNotices.ts";
import { createNotices, type Notices } from "./rules.ts";
import { openStore } from "./store.ts";

//
// The notices, one for the process.
//

let started: Promise<Notices> | undefined;

/** Calls `use` with each value of `source`, and with the one it has. */
function follow<T>(source: Source<T>, use: (value: T) => void): () => void {
  const read = () => {
    const now = current(source);
    if (now.kind === "value") {
      use(now.value);
    }
  };
  const stop = watch(source, read);
  read();
  return stop;
}

/** The apps' notices, of installed apps alone: none is asked for before all of those are known. */
function followApps(notices: Notices): void {
  const installed = () => {
    const names = current(apps.names);
    return names.kind === "value" && names.value.isWhole ? names.value.apps : undefined;
  };
  let isAsked = false;
  const read = () => {
    const all = installed();
    if (!all) {
      return;
    }
    notices.installed(id => all.has(id));
    if (!isAsked) {
      isAsked = true;
      void followAppNotices({
        take: takeAppNotices,
        stored: notices.storedOfApps(),
        store: (entries, last) => {
          const now = installed();
          if (now) {
            notices.fromApps(entries, last, id => now.has(id));
          }
          return now !== undefined;
        },
        pause: ms => new Promise(resolve => setTimeout(resolve, ms)),
        log,
      });
    }
  };
  watch(apps.names, read);
  read();
}

async function start(): Promise<Notices> {
  const shown = new LiveDb(openSqliteSync(":memory:"));
  // The live queries have one database a process, and in the desktop's one program this is it: a
  // part that wants another database must change that first, not take this place.
  // Before the first wait: a part that asks for the notices may query them in the same render. The
  // store makes its tables before it waits, too.
  setDb(shown);
  const path = join(process.env.HOME ?? "/nonexistent", "config/cache/desktop/notices.db");
  try {
    mkdirSync(dirname(path), { recursive: true, mode: 0o700 });
  } catch (error) {
    log(`[notices] no folder for the file: ${(error as Error).message}`);
  }
  const store = await openStore({
    shown: {
      all: (sql, params) => shown.raw.all(sql, params),
      run: (sql, params, tables) => shown.run(sql, params, tables),
      exec: sql => shown.raw.exec(sql),
      together: change => shown.transaction(change),
    },
    path,
    open: async at => (await LiveDb.open(at)).raw,
    later: (run, ms) => {
      const timer = setTimeout(run, ms);
      return () => clearTimeout(timer);
    },
    log,
  });
  const notices = createNotices(store, Date.now);

  // The lock first: until the compositor has said, nothing is shown or counted as seen.
  notices.setLocked(watchLocked(notices.setLocked).now !== false);
  watchDesktopArea(area => notices.setColumnOpen((area?.end ?? 0) > 0));

  const ends = () => {
    const runs = current(apps.runs);
    const names = current(apps.names);
    if (runs.kind === "value") {
      // An app is one that is installed: any program can have a unit of any name.
      notices.runs(runs.value.ends, names.kind === "value" ? id => names.value.apps.has(id) : undefined);
    }
  };
  watch(apps.runs, ends);
  watch(apps.names, ends);
  ends();

  followApps(notices);
  follow(storage.report, notices.storage);
  follow(power.battery, notices.battery);
  // Read once. `watch` may call before it has returned, so the helper is let go from both places.
  let isSaid = false;
  let stop: (() => void) | undefined;
  const read = () => {
    const now = current(said.session);
    if (!isSaid && now.kind !== "unknown") {
      isSaid = true;
      if (now.kind === "value") {
        notices.session(now.value);
      }
    }
    if (isSaid) {
      stop?.();
      stop = undefined;
    }
  };
  stop = watch(said.session, read);
  read();

  return notices;
}

export function startNotices(): Promise<Notices> {
  started ??= start();
  return started;
}
