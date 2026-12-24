import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { controller } from "@rouge-kit/react";
import {
  appsService, appsServiceError, current, installationsOf,
  type AppJob, type callService, type OfferedApp, type ServiceResult,
} from "@rouge-kit/system";
import type { StoreInventoryController } from "./useStoreInventory.ts";
import { useStoreJobs, type StoreJobsSource } from "./useStoreJobs.ts";

interface Request {
  readonly kind: "install" | "update" | "remove";
  readonly build: Pick<OfferedApp, "id" | "source" | "commit">;
  readonly reply: { readonly kind: "sending" } | ServiceResult<{ readonly job: string }>;
  /** An answer to Cancel says nothing about the outcome of the job. */
  readonly cancelReply?: { readonly kind: "sending" } | ServiceResult<Record<string, never>>;
  readonly isPending: boolean;
}

export interface StoreActionsController {
  /** The last request for this app, with the build shown at the press. */
  readonly request: Request | undefined;
  /** The acknowledged job, while retained. Its restart flag is from completion.
   *  For what is running now, use page.installed.openBuilds and needsRestart. */
  readonly job: AppJob | undefined;
  readonly install: (() => void) | undefined;
  readonly update: (() => void) | undefined;
  readonly remove: (() => void) | undefined;
  readonly cancel: (() => void) | undefined;
}

function finished(job: AppJob): boolean {
  return job.step === "done" || job.step === "failed" || job.step === "cancelled";
}

function busy(jobs: readonly AppJob[], id: string): boolean {
  return jobs.some(job => job.appId.kind === "value" && job.appId.value === id && !finished(job));
}

export const useStoreActions = controller(function useStoreActions(
  store: StoreInventoryController, source: StoreJobsSource, call: typeof callService,
): StoreActionsController {
  const { inventory, page, rereadLocal } = store;
  const { snapshot } = useStoreJobs(source);
  const jobs = snapshot.kind === "value" ? snapshot.value.jobs : undefined;
  const id = page?.selection.id;
  const isCurrent = page?.isCurrent;
  const [requests, setRequests] = useState(new Map<string, Request & { reading: object }>());
  // Cancel can return after the job ends or another press for the same build.
  const revise = useCallback((request: Request, change: Partial<Pick<Request, "cancelReply" | "isPending">>) => {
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
  const job = jobId ? jobs?.find(item => item.job === jobId) : undefined;
  const isBusy = !id || !jobs || busy(jobs, id);

  // A completion may be the first we hear about work from another window.
  // Compare only the last Watch and collect affected apps until List starts.
  const ended = useRef<Set<string> | undefined>(undefined);
  const interruptions = useRef(0);
  const affected = useRef<Set<string> | { except?: string }>(new Set());
  const reconcile = useCallback(() => {
    affected.current = new Set();
    rereadLocal();
  }, [rereadLocal]);
  useLayoutEffect(() => {
    if (!jobs) return;
    // A job can finish and disappear even before our first successful Watch.
    const didReconnect = interruptions.current !== source.interruptions;
    interruptions.current = source.interruptions;
    if (didReconnect) affected.current = {};
    const pending = affected.current;
    const next = new Set<string>();
    for (const item of jobs) {
      if (!finished(item) || item.appId.kind !== "value") continue;
      next.add(item.job);
      if (ended.current?.has(item.job)) continue;
      if (pending instanceof Set) pending.add(item.appId.value);
      else if (pending.except === item.appId.value) pending.except = undefined;
    }
    ended.current = next;
    const needsCheck = id && (pending instanceof Set ? pending.has(id) : pending.except !== id);
    if ((didReconnect && !id) || (needsCheck && !request?.isPending && isCurrent?.())) {
      reconcile();
    } else if (pending instanceof Set && pending.size > (inventory?.apps.length ?? jobs.length)) {
      // New installs need not be in our inventory. Bound the set by that
      // inventory, keeping only an unaffected current page on overflow.
      affected.current = { except: needsCheck ? undefined : id };
    }
  }, [source, jobs, id, inventory, request, isCurrent, reconcile]);

  // A missing row is normal just after acceptance. Check again if it
  // disappears or the page, inventory or connection is renewed.
  const reading = useMemo(() => ({}), [snapshot.kind, id, inventory, job?.job]);
  const isMissing = request?.reading !== reading && jobId !== undefined && !job;
  useEffect(() => {
    if (!request?.isPending || request.reply.kind === "sending" || !isCurrent?.()) return;
    const finish = () => {
      revise(request, { isPending: false });
      reconcile();
    };
    if (request.reply.kind === "unknown" || isMissing) {
      // A reply can be lost or a job expire during a disconnect. Identical
      // heartbeats are silent. Ask once, also on a deliberate inventory reload.
      if (isBusy) return;
      const check = new AbortController();
      void call(appsService.watch, {}, { signal: check.signal }).then(result => {
        if (check.signal.aborted || !isCurrent() || result.kind !== "done" || busy(result.value.jobs, request.build.id)) return;
        const live = current(source);
        if (live.kind === "value" && !busy(live.value.jobs, request.build.id)) finish();
      });
      return () => check.abort();
    }
    // Watch can report the end before the start call answers.
    if (!jobId || (job && finished(job))) finish();
  }, [request, jobId, job, isBusy, isMissing, source, call, reconcile, isCurrent, revise]);

  // Taking either Update or Remove must also retire the other action
  // before React renders the pending request.
  const ready = useRef<StoreActionsController | undefined>(undefined);
  const take = () => {
    const signal = lifetime.current?.signal;
    if (ready.current !== actions || !isCurrent?.() || current(source) !== snapshot || !signal || signal.aborted) return;
    ready.current = undefined;
    return signal;
  };
  function start(app: Request["build"],
    operation: { kind: "install" } | { kind: "update" | "remove"; installations: readonly string[] }) {
    const signal = take();
    if (!signal) return;
    const { kind } = operation;
    const build = { id: app.id, source: app.source, commit: app.commit };
    setRequests(previous => new Map(previous).set(build.id, { kind, build, reading, reply: { kind: "sending" }, isPending: true }));
    const result = operation.kind === "install" ? call(appsService.install, build, { signal }) :
      call(appsService[operation.kind], { id: build.id, installations: operation.installations }, { signal });
    void result.then(reply => {
      if (signal.aborted) return;
      const error = reply.kind === "failed" && appsServiceError(reply.error);
      const isPending = reply.kind === "done" || reply.kind === "unknown" || error === "Changed" || error === "InImage" ||
        (kind === "install" ? error === "AlreadyInstalled" || error === "OtherSource" : error === "NotInstalled") ||
        (kind === "update" && (error === "SourceOff" || error === "UnknownSource"));
      setRequests(previous => new Map(previous).set(build.id, { kind, build, reading, reply, isPending }));
    });
  }

  const offer = page?.offered?.kind === "done" ? page.offered.value : undefined;
  const canStart = !request?.isPending && !isBusy;
  const canInstall = canStart && inventory?.imageApps === "known" && page?.source?.isOn && !page.installed && offer?.can === "yes";
  const install = canInstall ? () => start(offer, { kind: "install" }) : undefined;

  // The account copy can be removed even if the system inventory is
  // incomplete or the source is off. Never take just one of its branches.
  const copy = page?.installed;
  const access = page?.access;
  const hasChanged = access?.kind === "changed" || page?.offered?.kind === "changed" ||
    (access?.kind === "failed" && appsServiceError(access.error) === "UnknownApp");
  const installations = canStart && !hasChanged && copy?.place === "account" && copy.source && copy.commit &&
    (!page.selection.offer || page.selection.offer.source === copy.source) &&
    (!offer || offer.can === "AlreadyInstalled" || offer.can === "not-known") ? installationsOf(copy) : undefined;
  const remove = copy && installations ? () => start(copy, { kind: "remove", installations }) : undefined;

  // List decides whether there is an update, even at the same commit.
  // The service picks the newest build for each installed branch.
  const lookError = page?.offered?.kind === "failed" && appsServiceError(page.offered.error);
  const canUpdate = installations && inventory?.imageApps === "known" && copy?.hasUpdate.kind === "value" &&
    copy.hasUpdate.value && lookError !== "SourceOff" && lookError !== "UnknownSource" &&
    copy.otherBranches.kind === "value" && [copy, ...copy.otherBranches.value].every(branch =>
      inventory.sources.some(source => source.name === branch.source && source.isOn));
  const update = canUpdate ? () => start(copy, { kind: "update", installations }) : undefined;

  const commit = page?.selection.offer?.commit ?? offer?.commit;
  const canCancel = request?.kind === "install" && request.isPending &&
    (!request.cancelReply || request.cancelReply.kind === "notSent") && job?.kind === "install" && job.by === "person" &&
    job.appId.kind === "value" && job.appId.value === request.build.id &&
    job.source === request.build.source && page?.source?.name === job.source &&
    page.offered?.kind !== "changed" && (commit === undefined || commit === request.build.commit) &&
    (job.step === "waiting" || job.step === "preparing" || job.step === "downloading");
  const cancel = canCancel ? () => {
    const signal = take();
    if (!signal) return;
    revise(request, { cancelReply: { kind: "sending" } });
    void call(appsService.cancel, { job: job.job }, { signal }).then(cancelReply => {
      if (!signal.aborted) revise(request, { cancelReply });
    });
  } : undefined;
  const actions = { request, job, install, update, remove, cancel };
  useLayoutEffect(() => {
    ready.current = actions;
    return () => { ready.current = undefined; };
  });
  return actions;
});
