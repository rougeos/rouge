// Which installations may have changed since something was read of them (T1331). The apps service
// has no word of its own for it, and a reinstall of the same build changes neither a desktop entry nor
// a commit, so it is taken from the jobs that `Watch` tells: one subscription for the whole process,
// pushed by the service, and nothing is polled.
//
// Not told, as no job says it: a change made with the `flatpak` command, and a kept app's folder that
// the person deleted. Read afresh (`readApp`) before acting on either.
import { appsService, type AppJob } from "./appsService.ts";
import { followAlways } from "./followAlways.ts";

export interface AppChanges {
  /** Take it before a read. The function answered says, at any later time, whether nothing has been
   *  told of `id` since, so one mark serves a whole list. False also while the service is not being
   *  watched, as then a change would not be seen: what was read may be shown as of then, and nothing
   *  is done by it. */
  readonly mark: () => (id: string) => boolean;
  readonly stop: () => void;
}

/** `undefined`: of any app. */
type Listener = (id: string | undefined) => void;

/** A job at one of these has written to the installation, or may have. Before them it has not. */
const WRITING: ReadonlySet<AppJob["step"]> = new Set(["installing", "removing", "done", "failed", "cancelled", "not-known"]);

const listeners = new Set<Listener>();
/** Counts what was told, to say what came before what. */
let told = 0;
let toldOfAll = 0;
const toldOf = new Map<string, number>();
/** Each job's step as the last answer had it; `undefined` while there is no answer to go by. */
let steps: ReadonlyMap<string, AppJob["step"]> | undefined;
let end: (() => void) | undefined;

function tell(id: string | undefined): void {
  told += 1;
  if (id === undefined) toldOfAll = told;
  else toldOf.set(id, told);
  listeners.forEach((listener) => listener(id));
}

function take(jobs: readonly AppJob[]): void {
  const before = steps;
  steps = new Map(jobs.map((job) => [job.job, job.step]));
  // The first answer of a connection: anything may have happened before it.
  if (before === undefined) return tell(undefined);
  for (const job of jobs) {
    if (job.appId.kind === "value" && WRITING.has(job.step) && before.get(job.job) !== job.step) tell(job.appId.value);
  }
}

function lose(): void {
  if (steps === undefined) return;
  steps = undefined;
  tell(undefined);
}

/** Calls `onChange` with the id of an app whose installation may have changed, or with `undefined` when
 *  it may be any: at the first answer of the service, and when it is lost. It is called as the service
 *  says it, before React draws: retire what was read of that app there, and read it again. Read once
 *  without waiting for a call, too. */
export function followAppChanges(onChange: Listener): AppChanges {
  const listener: Listener = (id) => onChange(id);
  let isStopped = false;
  listeners.add(listener);
  end ??= followAlways(appsService.watch, {
    name: "apps.changes",
    onValue: ({ jobs }) => take(jobs),
    onLost: lose,
    onNoService: () => {},
    onUnknown: () => {},
  });
  return {
    mark: () => {
      const at = told;
      return (id) => !isStopped && steps !== undefined && toldOfAll <= at && (toldOf.get(id) ?? 0) <= at;
    },
    stop: () => {
      isStopped = true;
      listeners.delete(listener);
      if (listeners.size > 0) return;
      end?.();
      end = undefined;
      // Nothing is watched from here on: what was marked before holds no longer.
      steps = undefined;
      toldOfAll = ++told;
    },
  };
}
