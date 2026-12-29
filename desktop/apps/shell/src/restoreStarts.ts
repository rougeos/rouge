// Which apps of the last session to start, and what the compositor is told of each (T426, T1806;
// docs/proposals/restoring-apps.md, "Coming back"). The compositor decides which and when: each app
// that it lists is started at once, in the list's order, and no other order or pace is kept here.
//
// - `started` as the app's unit runs, or as the start answers, whichever comes first.
// - `failed` as it could not be started, or a start of it has ended. Of one that showed its windows
//   the compositor makes nothing.
// - An app that runs already is said to be `started` at once, and nothing more is said of it: by the
//   program that was here before this one, by the person's press, by the image (Files runs from the
//   sign-in on, with no window). It is still listed, so it has not asked for its windows: one that is
//   reached on the bus is asked once more, which starts no second one and makes it ask; one that only
//   its command line reaches is not started again. So nothing is started before the runs are known,
//   or known not to be had.
// - The list of what a person had open is private: no line names an app.
//
// The runs are watched while an app is to be started or may still end with no window, and no longer:
// after `WINDOWS_MS` the compositor has given such an app up itself.
import type { StartResult } from "@rouge-kit/apps";
import type { AppRuns, SystemValue } from "@rouge-kit/system";

//
// Types.
//

export interface RestoreDoing {
  /** Starts an app, with no press. `isRunning`: it runs already, so none that would be a second one
   *  is made. */
  readonly start: (id: string, isRunning: boolean) => Promise<StartResult["kind"]>;
  readonly say: (word: "started" | "failed", id: string) => void;
  readonly log: (text: string) => void;
  /** Watches the apps' runs, `onChange` at each change. */
  readonly watchRuns: (onChange: () => void) => { readonly now: () => SystemValue<AppRuns>; readonly stop: () => void };
  /** Calls `then` once, after `ms`; returns the way not to. */
  readonly after: (ms: number, then: () => void) => () => void;
}

/** An app that was taken up and may still be said something of. */
interface Taken {
  /** The starts of it that were there before: their ends say nothing of this one. */
  readonly before: ReadonlySet<string>;
  hasRun: boolean;
  isSaid: boolean;
  forget?: () => void;
}

//
// Constants.
//

/** How long the compositor gives an app to show its windows. */
const WINDOWS_MS = 60_000;

const FAILURES: ReadonlySet<StartResult["kind"]> = new Set(["appMissing", "refused", "startFailed"] as const);

//
// The rules.
//

/** Takes each list of the apps that are to be started, as it changes. */
export function restoreStarts(doing: RestoreDoing): (listed: readonly string[]) => void {
  let listed: readonly string[] = [];
  /** Those of the list that were taken up: a line that was on its way still names them. */
  const handled = new Set<string>();
  const taken = new Map<string, Taken>();
  let runs: ReturnType<RestoreDoing["watchRuns"]> | undefined;

  const said = (id: string, app: Taken) => {
    if (!app.isSaid) {
      app.isSaid = true;
      doing.say("started", id);
      app.forget = doing.after(WINDOWS_MS, () => {
        taken.delete(id);
        step();
      });
    }
  };

  const failed = (id: string, app: Taken) => {
    app.forget?.();
    taken.delete(id);
    doing.say("failed", id);
  };

  const answered = (id: string, app: Taken, kind: StartResult["kind"]) => {
    if (taken.get(id) !== app) {
      return;
    }
    if (FAILURES.has(kind)) {
      failed(id, app);
      doing.log(`[restore] an app of the last session could not be started: ${kind}`);
    } else {
      said(id, app);
    }
    step();
  };

  const step = () => {
    if (taken.size === 0 && listed.every(id => handled.has(id))) {
      runs?.stop();
      runs = undefined;
      return;
    }
    runs ??= doing.watchRuns(() => step());
    const seen = runs.now();
    if (seen.kind === "unknown") {
      return;
    }
    const known = seen.kind === "value" ? seen.value : { runs: [], ends: [] };
    const isRunning = (id: string) => known.runs.some(run => run.id === id && run.state !== "ending");
    for (const id of listed.filter(id => !handled.has(id))) {
      handled.add(id);
      taken.get(id)?.forget?.();
      taken.delete(id);
      if (isRunning(id)) {
        doing.say("started", id);
        doing.start(id, true).catch(() => {});
        continue;
      }
      const before = new Set([...known.runs, ...known.ends].filter(run => run.id === id).map(run => run.start));
      const app: Taken = { before, hasRun: false, isSaid: false };
      taken.set(id, app);
      doing.start(id, false).then(
        kind => answered(id, app, kind),
        () => answered(id, app, "startFailed"),
      );
    }
    // With no reading (no service manager to ask, or the helper gone) nothing is known to have run
    // or ended: the start's answer counts, and the compositor's own limit does the rest.
    for (const [id, app] of seen.kind === "value" ? taken : []) {
      if (isRunning(id)) {
        app.hasRun = true;
        said(id, app);
      } else if (app.hasRun || known.ends.some(end => end.id === id && !app.before.has(end.start))) {
        failed(id, app);
      }
    }
    if (taken.size === 0) {
      step();
    }
  };

  return next => {
    listed = next;
    for (const id of handled) {
      if (!next.includes(id)) {
        handled.delete(id);
      }
    }
    step();
  };
}
