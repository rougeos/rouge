import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { controller } from "@rouge-kit/react";
import { appsService, current, type AppJob, type callService, type ServiceResult } from "@rouge-kit/system";
import type { StoreInventoryController } from "./useStoreInventory.ts";
import { useStoreJobs, type StoreJobsSource } from "./useStoreJobs.ts";

interface Request {
  readonly reply: { readonly kind: "sending" } | ServiceResult<{ readonly job: string }>;
  readonly cancelReply?: { readonly kind: "sending" } | ServiceResult<Record<string, never>>;
  readonly isPending: boolean;
}

export interface StoreUpdatesController {
  readonly request: Request | undefined;
  /** Only our acknowledged group. Each app's result stays in useStoreJobs,
   *  including failures when the group as a whole succeeded. */
  readonly job: AppJob | undefined;
  readonly updateAll: (() => void) | undefined;
  readonly cancel: (() => void) | undefined;
}

function finished(job: AppJob): boolean {
  return job.step === "done" || job.step === "failed" || job.step === "cancelled";
}

function busy(jobs: readonly AppJob[]): boolean {
  return jobs.some(job => job.kind === "updateAll" && !finished(job));
}

// One owner for the Updates inventory, above the windows that read it.
// App detail inventories keep their own actions and local refreshes.
export const useStoreUpdates = controller(function useStoreUpdates(
  store: StoreInventoryController, source: StoreJobsSource, call: typeof callService,
): StoreUpdatesController {
  const { inventory, rereadLocal } = store;
  const { snapshot } = useStoreJobs(source);
  const jobs = snapshot.kind === "value" ? snapshot.value.jobs : undefined;
  const isBusy = !jobs || busy(jobs);
  const reading = useMemo(() => ({}), [snapshot.kind, inventory, isBusy]);
  const [request, setRequest] = useState<Request & { reading: object }>();
  const receipt = request?.reply.kind === "done" ? request.reply.value.job : undefined;
  const job = receipt ? jobs?.find(row => row.job === receipt && row.kind === "updateAll" &&
    row.appId.kind === "missing" && row.appId.reason === "many" && row.by === "person") : undefined;

  // A completion can precede its receipt, or be entirely automatic.
  // One local read covers all new ends and any concurrent reconnect.
  const verifying = useRef<AbortController | undefined>(undefined);
  const ends = useRef(new Set<string>());
  const interruptions = useRef(0);
  const hasRefreshed = useRef(false);
  useLayoutEffect(() => {
    if (!jobs) return;
    const next = jobs.filter(row => row.kind === "updateAll" && finished(row)).map(row => row.job);
    if (interruptions.current !== source.interruptions || next.some(id => !ends.current.has(id))) {
      // A still outstanding check can have sampled the group before it
      // finished. Let the new inventory start a fresh check in its place.
      if (request?.reply.kind === "unknown") {
        verifying.current?.abort();
        verifying.current = undefined;
      }
      hasRefreshed.current = true;
      rereadLocal();
    }
    // Changes to another app or the automatic setting do not invalidate
    // the List we just requested. Another active group does.
    if (isBusy) hasRefreshed.current = false;
    interruptions.current = source.interruptions;
    ends.current = new Set(next);
  }, [source, jobs, isBusy, rereadLocal, request]);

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
    void call(appsService.watch, {}, { signal: check.signal }).then(result => {
      if (check.signal.aborted) return;
      verifying.current = undefined;
      if (result.kind !== "done" || busy(result.value.jobs)) return;
      const live = current(source);
      if (live.kind !== "value" || busy(live.value.jobs)) return;
      setRequest({ ...request, isPending: false });
      if (!hasRefreshed.current) rereadLocal();
    });
  }, [request, receipt, job, isBusy, reading, source, call, rereadLocal]);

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

  const updateAll = isBusy || request?.isPending ? undefined : () => {
    const signal = take();
    if (!signal) return;
    hasRefreshed.current = false;
    setRequest({ reply: { kind: "sending" }, isPending: true, reading });
    void call(appsService.updateAll, {}, { signal }).then(reply => {
      if (!signal.aborted) setRequest({ reply, isPending: reply.kind === "done" || reply.kind === "unknown", reading });
    });
  };
  const cancel = job && request?.isPending && (!request.cancelReply || request.cancelReply.kind === "notSent") &&
    (job.step === "waiting" || job.step === "preparing" || job.step === "downloading") ? () => {
      const signal = take();
      if (!signal) return;
      setRequest({ ...request, cancelReply: { kind: "sending" } });
      void call(appsService.cancel, { job: job.job }, { signal }).then(cancelReply => {
        if (!signal.aborted) setRequest(last => last?.isPending && last.reply === request.reply ? { ...last, cancelReply } : last);
      });
    } : undefined;
  const actions = { request, job, updateAll, cancel };
  useLayoutEffect(() => {
    ready.current = actions;
    return () => { ready.current = undefined; };
  });
  return actions;
});
