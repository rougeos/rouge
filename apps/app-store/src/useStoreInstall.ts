import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { controller } from "@rouge-kit/react";
import {
  appsService, appsServiceError, current, type AppJob, type callService, type OfferedApp, type OwnSource, type ServiceResult,
} from "@rouge-kit/system";
import type { StoreInventoryController } from "./useStoreInventory.ts";
import { useStoreJobs } from "./useStoreJobs.ts";

interface Install {
  readonly build: Pick<OfferedApp, "id" | "source" | "commit">;
  readonly reply: { readonly kind: "sending" } | ServiceResult<{ readonly job: string }>;
  /** An answer to Cancel says nothing about the outcome of the job. */
  readonly cancelReply?: { readonly kind: "sending" } | ServiceResult<Record<string, never>>;
  readonly isPending: boolean;
}

export interface StoreInstallController {
  /** The last request for this app, with the source and build it named. */
  readonly request: Install | undefined;
  /** Only the exact job acknowledged by the service, while retained. */
  readonly job: AppJob | undefined;
  readonly install: (() => void) | undefined;
  readonly cancel: (() => void) | undefined;
}

function finished(job: AppJob): boolean {
  return job.step === "done" || job.step === "failed" || job.step === "cancelled";
}

function busy(jobs: readonly AppJob[], id: string): boolean {
  return jobs.some(job => job.appId.kind === "value" && job.appId.value === id && !finished(job));
}

export const useStoreInstall = controller(function useStoreInstall(
  store: StoreInventoryController, source: OwnSource<readonly AppJob[]>, call: typeof callService,
): StoreInstallController {
  const { inventory, page, rereadLocal } = store;
  const { jobs } = useStoreJobs(source);
  const id = page?.selection.id;
  const isCurrent = page?.isCurrent;
  const [requests, setRequests] = useState(new Map<string, Install & { reading: object }>());
  // Cancel can return after the job ends or another press for the same build.
  const update = useCallback((request: Install, change: Partial<Pick<Install, "cancelReply" | "isPending">>) => {
    setRequests(previous => {
      const latest = previous.get(request.build.id);
      if (latest?.build !== request.build) return previous;
      return new Map(previous).set(request.build.id, { ...latest, ...change });
    });
  }, []);
  const lifetime = useRef<AbortController | undefined>(undefined);
  useLayoutEffect(() => {
    const scope = new AbortController();
    lifetime.current = scope;
    return () => scope.abort();
  }, []);

  // Reconcile when visiting the app in question. A long download must not
  // block another app or replace its offer when this one finishes.
  const request = id ? requests.get(id) : undefined;
  const jobId = request?.reply.kind === "done" ? request.reply.value.job : undefined;
  const job = jobId && jobs.kind === "value" ? jobs.value.find(item => item.job === jobId) : undefined;
  const isBusy = !id || jobs.kind !== "value" || busy(jobs.value, id);
  // A missing row is normal just after acceptance. Check again if it
  // disappears or the page, inventory or connection is renewed.
  const reading = useMemo(() => ({}), [jobs.kind, id, inventory, job?.job]);
  const isMissing = request?.reading !== reading && jobId !== undefined && !job;
  useEffect(() => {
    if (!request?.isPending || request.reply.kind === "sending" || !isCurrent?.()) return;
    const finish = () => {
      update(request, { isPending: false });
      rereadLocal();
    };
    if (request.reply.kind === "unknown" || isMissing) {
      // A reply can be lost or a job expire during a disconnect. Identical
      // heartbeats are silent. Ask once, also on a deliberate inventory reload.
      if (isBusy) return;
      const check = new AbortController();
      void call(appsService.watch, {}, { signal: check.signal }).then(result => {
        if (check.signal.aborted || !isCurrent() || result.kind !== "done" || busy(result.value.jobs, request.build.id)) return;
        const live = current(source);
        if (live.kind === "value" && !busy(live.value, request.build.id)) finish();
      });
      return () => check.abort();
    }
    // Watch can report the end before the start call answers.
    if (!jobId || (job && finished(job))) finish();
  }, [request, jobId, job, isBusy, isMissing, source, call, rereadLocal, isCurrent, update]);

  const ready = useRef<(() => void) | undefined>(undefined);
  const take = (action: () => void) => {
    const signal = lifetime.current?.signal;
    if (ready.current !== action || !isCurrent?.() || current(source) !== jobs || !signal || signal.aborted) return;
    ready.current = undefined;
    return signal;
  };
  const offer = page?.offered?.kind === "done" ? page.offered.value : undefined;
  const canInstall = !request?.isPending && !isBusy && inventory?.imageApps === "known" &&
    page?.source?.isOn && !page.installed && offer?.can === "yes";
  const install = canInstall ? function install() {
    const signal = take(install);
    if (!signal) return;
    const build = { id: offer.id, source: offer.source, commit: offer.commit };
    setRequests(previous => new Map(previous).set(build.id, { build, reading, reply: { kind: "sending" }, isPending: true }));
    void call(appsService.install, build, { signal }).then(reply => {
      if (signal.aborted) return;
      const isPending = reply.kind === "done" || reply.kind === "unknown" ||
        (reply.kind === "failed" && appsServiceError(reply.error) === "Changed");
      setRequests(previous => new Map(previous).set(build.id, { build, reading, reply, isPending }));
    });
  } : undefined;
  const commit = page?.selection.offer?.commit ?? offer?.commit;
  const canCancel = request?.isPending && !request.cancelReply && job?.kind === "install" && job.by === "person" &&
    job.appId.kind === "value" && job.appId.value === request.build.id &&
    job.source === request.build.source && page?.source?.name === job.source &&
    page.offered?.kind !== "changed" && (commit === undefined || commit === request.build.commit) &&
    (job.step === "waiting" || job.step === "preparing" || job.step === "downloading");
  const cancel = canCancel ? function cancel() {
    const signal = take(cancel);
    if (!signal) return;
    update(request, { cancelReply: { kind: "sending" } });
    void call(appsService.cancel, { job: job.job }, { signal }).then(cancelReply => {
      if (!signal.aborted) update(request, { cancelReply });
    });
  } : undefined;
  useLayoutEffect(() => {
    ready.current = install ?? cancel;
    return () => { ready.current = undefined; };
  }, [install, cancel]);
  return { request, job, install, cancel };
});
