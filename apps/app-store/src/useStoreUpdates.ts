import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { controller } from "@rouge-kit/react";
import { appsService, current, type AppJob, type callService, type ServiceResult } from "@rouge-kit/system";
import type { StoreInventoryController } from "./useStoreInventory.ts";
import { mayChangeSharedParts } from "./useStoreActions.ts";
import { useStoreJobs, type StoreJobsSource } from "./useStoreJobs.ts";

interface Request {
  /** The automatic group displayed at the press, if any. */
  readonly automaticJob?: string;
  readonly reply: { readonly kind: "sending" } | ServiceResult<{ readonly job: string }>;
  readonly cancelReply?: { readonly kind: "sending" } | ServiceResult<Record<string, never>>;
  readonly isPending: boolean;
}

export interface StoreUpdatesController {
  readonly request: Request | undefined;
  /** Only our acknowledged group. Each app's result stays in useStoreJobs,
   *  including failures when the group as a whole succeeded. */
  readonly job: AppJob | undefined;
  /** A press while the service updates by itself is given that group, which stays the service's:
   *  it is ours to tell of, and not ours to cancel. */
  readonly joined: AppJob | undefined;
  readonly updateAll: (() => void) | undefined;
  readonly updateNow: (() => void) | undefined;
  readonly cancel: (() => void) | undefined;
}

function finished(job: AppJob): boolean {
  return job.step === "done" || job.step === "failed" || job.step === "cancelled";
}

function isActiveGroup(job: AppJob): boolean {
  return job.kind === "updateAll" && !finished(job);
}

function uniqueGroup(jobs: readonly AppJob[], id: string): AppJob | undefined {
  const matches = jobs.filter(row => row.job === id);
  const row = matches[0];
  return id && matches.length === 1 && row.kind === "updateAll" && row.source === undefined &&
    row.appId.kind === "missing" && row.appId.reason === "many" ? row : undefined;
}

function isInterruptible(job: AppJob): boolean {
  return job.step === "waiting" || job.step === "preparing" || job.step === "downloading";
}

// One owner for the Updates inventory, above the windows that read it.
// App detail inventories keep their own actions and local refreshes.
export const useStoreUpdates = controller(function useStoreUpdates(
  store: StoreInventoryController, source: StoreJobsSource, call: typeof callService,
): StoreUpdatesController {
  const { inventory, recheckLocal } = store;
  const { snapshot } = useStoreJobs(source);
  const jobs = snapshot.kind === "value" ? snapshot.value.jobs : undefined;
  const active = jobs?.filter(isActiveGroup);
  const isBusy = !active || active.length > 0;
  const running = jobs && active?.length === 1 ? uniqueGroup(jobs, active[0].job) : undefined;
  const reading = useMemo(() => ({}), [snapshot.kind, inventory, isBusy]);
  const [request, setRequest] = useState<Request & { reading: object }>();
  // UpdateAll takes no expected ID. If the automatic group ended in
  // transit, even a successful receipt can describe a different group.
  const returned = request?.reply.kind === "done" ? request.reply.value.job : undefined;
  const receipt = request?.automaticJob && request.automaticJob !== returned ? undefined : returned;
  const acknowledged = jobs && receipt ? uniqueGroup(jobs, receipt) : undefined;
  const job = acknowledged?.by === "person" ? acknowledged : undefined;

  // A completion can precede its receipt, or be entirely automatic.
  // One local read covers all new ends and any concurrent reconnect.
  const verifying = useRef<AbortController | undefined>(undefined);
  const ends = useRef(new Set<string>());
  const interruptions = useRef(0);
  const hasRefreshed = useRef(false);
  const mayHaveInstalledApps = inventory?.apps.length !== 0 || store.isStale;
  useLayoutEffect(() => {
    if (!jobs) return;
    // An automatic update held for an open app runs later on its own.
    // During a group, one read at the end still covers all its parts.
    const next = jobs.filter(row => finished(row) && (row.kind === "updateAll" ||
      (row.kind === "update" && row.appId.kind === "value") || mayChangeSharedParts(row)));
    const checkGroup = interruptions.current !== source.interruptions ||
      next.some(row => row.kind === "updateAll" && !ends.current.has(row.job));
    // A new install can only affect a previous offer if there was one.
    // It cannot settle or invalidate a check for a missing group receipt.
    if (checkGroup || (!isBusy && next.some(row =>
      (row.kind !== "install" || mayHaveInstalledApps) && !ends.current.has(row.job)))) {
      // A still outstanding check can have sampled the group before it
      // finished. Let the new inventory start a fresh check in its place.
      if (!receipt && checkGroup) {
        verifying.current?.abort();
        verifying.current = undefined;
      }
      hasRefreshed.current = true;
      recheckLocal();
    }
    // Another active group invalidates the List we just requested.
    if (isBusy) hasRefreshed.current = false;
    interruptions.current = source.interruptions;
    ends.current = new Set(next.map(row => row.job));
  }, [source, jobs, isBusy, mayHaveInstalledApps, recheckLocal, receipt]);

  useEffect(() => {
    if (isBusy || job) {
      verifying.current?.abort();
      verifying.current = undefined;
    }
    if (!request?.isPending || request.reply.kind === "sending") return;
    if (job) {
      if (finished(job)) setRequest({ ...request, isPending: false });
      return;
    }
    // A missing row is ordinary just after a receipt. If it disappeared,
    // the reading was renewed or the receipt was lost, check once again.
    // Absence releases the action but never attributes another job to us.
    if (isBusy || verifying.current || (receipt && request.reading === reading)) return;
    const check = new AbortController();
    verifying.current = check;
    source.requests.freshWatch(call, check.signal, result => {
      verifying.current = undefined;
      if (result.kind !== "done" || result.value.jobs.some(isActiveGroup)) return;
      const live = current(source);
      if (live.kind !== "value" || live.value.jobs.some(isActiveGroup)) return;
      setRequest({ ...request, isPending: false });
      if (!hasRefreshed.current) recheckLocal();
    });
  }, [request, receipt, job, isBusy, reading, source, call, recheckLocal]);

  const lifetime = useRef<AbortController | undefined>(undefined);
  useLayoutEffect(() => {
    const scope = new AbortController();
    lifetime.current = scope;
    return () => {
      scope.abort();
      verifying.current?.abort();
      verifying.current = undefined;
    };
  }, []);
  const ready = useRef<StoreUpdatesController | undefined>(undefined);
  function take() {
    const signal = lifetime.current?.signal;
    if (!signal || signal.aborted || ready.current !== actions || current(source) !== snapshot) return;
    ready.current = undefined;
    return signal;
  }

  function start(automaticJob?: string) {
    const signal = take();
    if (!signal) return;
    hasRefreshed.current = false;
    setRequest({ automaticJob, reply: { kind: "sending" }, isPending: true, reading });
    void call(appsService.updateAll, {}, { signal }).then(reply => {
      if (!signal.aborted) {
        setRequest({ automaticJob, reply, isPending: reply.kind === "done" || reply.kind === "unknown", reading });
      }
    });
  }
  const updateAll = !store.canManage || isBusy || request?.isPending ? undefined : () => start();
  const updateNow = store.canManage && running?.by === "itself" && isInterruptible(running) && !request?.isPending
    ? () => start(running.job) : undefined;
  const cancel = store.canManage && job && running === job && request?.isPending && (!request.cancelReply || request.cancelReply.kind === "notSent") &&
    isInterruptible(job) ? () => {
      const signal = take();
      if (!signal) return;
      setRequest({ ...request, cancelReply: { kind: "sending" } });
      void call(appsService.cancel, { job: job.job }, { signal }).then(cancelReply => {
        if (!signal.aborted) setRequest(last => last?.isPending && last.reply === request.reply ? { ...last, cancelReply } : last);
      });
    } : undefined;
  const joined = job ? undefined : acknowledged;
  const actions = { request, job, joined, updateAll, updateNow, cancel };
  useLayoutEffect(() => {
    ready.current = actions;
    return () => { ready.current = undefined; };
  });
  return actions;
});
