import {
  appsService, appsServiceError, installationsOf,
  type AppJob, type AppJobs, type AppsServiceError, type InstalledApp, type callService, type followService,
} from "@rouge-kit/system";
import { removalSession, type RemovalTarget, type RemovalReply } from "./appRemoval.ts";

function matches(app: InstalledApp, target: RemovalTarget) {
  const ids = installationsOf(app);
  return app.place === target.place && app.source === target.source && app.isInImage === false &&
    ids && ids.length === target.installations.length && ids.every(id => target.installations.includes(id));
}

function failure(error: AppsServiceError): RemovalReply {
  // A restart can interrupt the report after the installation disappeared.
  if (error === "Interrupted") return "unknown";
  return error === "Changed" ? "changed" : "refused";
}

function finished(job: AppJob) {
  return job.step === "done" || job.step === "failed" || job.step === "cancelled";
}

// A missing receipt cannot identify any job. Even so, wait for work on this
// app to finish before allowing another choice.
function inspect(jobs: readonly AppJob[], target: RemovalTarget, receipt?: string): RemovalReply | "busy" | undefined {
  const sameApp = (job: AppJob) => job.appId.kind === "value" && job.appId.value === target.id;
  const found = receipt ? jobs.filter(job => job.job === receipt) : [];
  const job = found.length === 1 ? found[0] : undefined;
  if (job && job.kind === "remove" && job.by === "person" && sameApp(job)) {
    if (job.source === undefined && job.step === "done" && !job.hasChanged) return "alreadyAbsent";
    if (job.source === target.source) {
      if (job.step === "done") return job.hasChanged ? "completed" : "alreadyAbsent";
      if (job.step === "failed") return failure(job.error);
      if (job.step === "cancelled") return "refused";
    }
  }
  if (jobs.some(item => sameApp(item) && !finished(item))) return "busy";
  return receipt ? undefined : "unknown";
}

// All windows share one Watch, only while work needs it. A session can end
// the wait, but neither closing a window nor losing the reply stops the job.
export function removalJobs(call: typeof callService, follow: typeof followService, signal: AbortSignal) {
  const waiting = new Set<(snapshot?: AppJobs) => void>();
  const unresolved = new Set<string>();

  async function watch() {
    const stop = new AbortController();
    function report(snapshot?: AppJobs) {
      if (stop.signal.aborted) return;
      for (const take of waiting) take(snapshot);
      if (!waiting.size) stop.abort();
    }
    if (!signal.aborted) {
      const end = await follow(appsService.watch, {}, {
        signal: AbortSignal.any([signal, stop.signal]), onProgress: report,
      });
      if (end.kind === "done") report(end.value);
    }
    report();
  }

  async function idle(target: RemovalTarget) {
    const latest = await call(appsService.watch, {}, { signal });
    return latest.kind === "done" && inspect(latest.value.jobs, target) !== "busy";
  }

  // The first full snapshot also includes a job that ended before receipt.
  // On a lost connection or a missing row, ask again once. Never repeat Remove.
  async function outcome(target: RemovalTarget, receipt: string | undefined): Promise<RemovalReply> {
    for (let attempt = 0; attempt < 2 && !signal.aborted; attempt++) {
      const joined = waiting.size > 0;
      const result = await new Promise<RemovalReply | undefined>(resolve => {
        function take(snapshot?: AppJobs) {
          const reply = snapshot && inspect(snapshot.jobs, target, receipt);
          if (reply === "busy") return;
          waiting.delete(take);
          resolve(reply);
        }
        waiting.add(take);
        // Reconnect all pending jobs together, even with an immediate first snapshot.
        if (waiting.size === 1) queueMicrotask(() => void watch());
      });
      if (!result) continue;
      // Without a receipt, a snapshot in flight before the submission
      // could look idle. Require a new reading before trusting that absence.
      if (!receipt && joined && !await idle(target)) continue;
      return result;
    }
    unresolved.add(target.id);
    return "unknown";
  }

  const read = (visit: AbortSignal) => call(appsService.list, {}, { signal: AbortSignal.any([signal, visit]) });
  return removalSession("keepOnly", read, async (target, choice) => {
    if (choice !== "keep" || signal.aborted) return "refused";
    // After a disconnect without a final snapshot, even a new choice
    // needs evidence that the earlier job is no longer active.
    if (unresolved.has(target.id)) {
      if (!await idle(target)) return "unknown";
      unresolved.delete(target.id);
    }
    const before = await call(appsService.list, {}, { signal });
    if (before.kind !== "done" || signal.aborted) return "refused";
    const app = before.value.apps.find(item => item.id === target.id);
    if (!app || !matches(app, target)) return "changed";

    const { id, installations } = target;
    const answer = await call(appsService.remove, { id, installations }, { signal });
    if (answer.kind === "notSent") return "refused";
    let result: RemovalReply;
    if (answer.kind === "failed") {
      result = failure(appsServiceError(answer.error));
    } else {
      result = await outcome(target, answer.kind === "done" ? answer.value.job : undefined);
    }
    if (signal.aborted) return "unknown";
    const after = await call(appsService.list, {}, { signal });
    if (result !== "completed" && result !== "alreadyAbsent") return result;
    if (signal.aborted || after.kind !== "done" || after.value.imageApps !== "known") return "unknown";
    const present = after.value.apps.find(item => item.id === id);
    if (!present) return result;
    return matches(present, target) === false ? "changed" : "unknown";
  });
}
