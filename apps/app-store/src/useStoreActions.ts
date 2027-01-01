import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useSyncExternalStore } from "react";
import { controller } from "@rouge-kit/react";
import {
  appsService, appsServiceError, current, installationsOf, useSystemValue,
  type AppJob, type AppJobs, type callService, type OfferedApp, type ServiceResult, type SystemValue,
} from "@rouge-kit/system";
import { lastListStarted, readQueue, type StoreInventoryController } from "./useStoreInventory.ts";
import type { StoreJobsSource } from "./useStoreJobs.ts";

type InstallSource = "verified" | "changed" | "unknown";

export interface AppRequest {
  /** Local evidence only. Install takes the name and commit, never this mark. */
  readonly reviewedMark?: string;
  readonly completed?: {
    readonly job: AppJob;
    readonly order: number;
    readonly hasLostCopy: boolean;
    readonly sourceMark?: string;
    readonly sourcesMark?: string;
    readonly installation?: string;
  };
  readonly kind: "install" | "update" | "remove";
  readonly build: Pick<OfferedApp, "id" | "source" | "commit">;
  readonly reply: { readonly kind: "sending" } | ServiceResult<{ readonly job: string }>;
  /** How its job failed. */
  readonly failed?: AppJob;
  /** What the person pressed Install on, for the row that Library shows of it. */
  readonly name?: string;
  readonly selection?: NonNullable<StoreInventoryController["page"]>["selection"];
  /** An answer to Cancel says nothing about the outcome of the job. */
  readonly cancelReply?: { readonly kind: "sending" } | ServiceResult<Record<string, never>>;
  readonly isPending: boolean;
}

export interface StoreActionsController {
  /** Pass along with this inventory to useStoreIndex, even without a selected app. */
  readonly catalogs: { readonly isStale: boolean; readonly isCurrent: () => boolean };
  /** The last request for this app, with the build shown at the press. */
  readonly request: AppRequest | undefined;
  /** The acknowledged job. Its restart flag is historical. */
  readonly job: AppJob | undefined;
  /** Current restart advice only when List and Watch agree on the open builds. */
  readonly needsRestart: boolean | undefined;
  /** Compare today's source to the selection, separately from the job's result. */
  readonly installSource: InstallSource | undefined;
  readonly reservation: "app" | "package" | undefined;
  readonly install: (() => void) | undefined;
  readonly update: (() => void) | undefined;
  readonly remove: (() => void) | undefined;
  readonly cancel: (() => void) | undefined;
}

function sourcesMark(snapshot: SystemValue<AppJobs>) {
  return snapshot.kind === "value" && snapshot.value.sourcesMark.kind === "value" ? snapshot.value.sourcesMark.value : undefined;
}

// A List can be ahead of Watch too. Check each new disagreement once.
// A missing reading waits for another observation rather than polling.
function disagrees(now?: string, listed?: string, previousNow?: string, previousList?: string) {
  return now !== undefined && now !== listed && (previousNow !== now || (listed !== undefined && previousList !== listed));
}

function finished(job: AppJob): boolean {
  return job.step === "done" || job.step === "failed" || job.step === "cancelled";
}

// An install or update can replace another app's extension. Watch names
// only the requested app, or no app for a separate shared update.
export function mayChangeSharedParts(job: AppJob): boolean {
  return job.step === "done" && job.hasChanged && (job.appId.kind === "value"
    ? job.kind === "install" || job.kind === "update"
    : job.kind === "update" && job.appId.reason === "shared");
}

function busy(jobs: readonly AppJob[], id: string): boolean {
  return jobs.some(job => job.appId.kind === "value" && job.appId.value === id && !finished(job));
}

// One set of requests for the lifetime of the Store's shared Watch. A
// window owns its offer and its inventory, never another window's writes.
export function storeRequests() {
  const byId = new Map<string, AppRequest>();
  const listeners = new Set<(settled?: string) => void>();
  let scope = new AbortController();
  const renewed = new WeakMap<AppRequest, string>();
  const checks = new Map<AppRequest, { stop: AbortController; readers: Set<() => void> }>();
  // One of Software's two Watches follows the account. Every lost receipt,
  // including Update All, gets a turn on the other after its own write.
  const enqueue = readQueue(1);
  function freshWatch(call: typeof callService, signal: AbortSignal, answer: (result: ServiceResult<AppJobs>) => void) {
    enqueue(signal, async () => {
      const result = await call(appsService.watch, {}, { signal });
      if (!signal.aborted) {
        answer(result);
      }
    });
  }

  let all: readonly AppRequest[] = [];
  function put(request: AppRequest, settled?: string) {
    byId.set(request.build.id, request);
    all = [...byId.values()];
    listeners.forEach(notify => notify(settled));
  }

  return {
    get signal() { return scope.signal; },
    get: (id: string) => byId.get(id),
    put,
    freshWatch,
    /** Every request of this process, for a view that lists them. */
    all: () => all,
    forget(id: string) {
      if (!byId.delete(id)) return;
      all = [...byId.values()];
      listeners.forEach(notify => notify());
    },
    subscribe(notify: (settled?: string) => void) {
      listeners.add(notify);
      return () => { listeners.delete(notify); };
    },
    revise(request: AppRequest, change: Partial<Pick<AppRequest, "cancelReply" | "isPending" | "completed" | "failed">>) {
      const latest = byId.get(request.build.id);
      if (latest?.build !== request.build || (change.isPending === false && !latest.isPending)) return;
      put({ ...latest, ...change }, change.isPending === false ? request.build.id : undefined);
    },
    // Share the last post-install observation, ordered by read start across windows.
    observe(request: AppRequest, store: StoreInventoryController, canConfirmAbsence: boolean) {
      const { completed, build } = request;
      const { inventory, listOrder } = store;
      if (!completed || listOrder <= completed.order || byId.get(build.id) !== request) return;
      const copy = inventory?.apps.find(app => app.id === build.id);
      const listedSource = inventory?.sources.find(item => item.name === build.source);
      const key = copy?.installation.kind === "value" ? copy.installation.value : undefined;
      // A successful List always covers the account. Once its copy is gone,
      // the same build can belong to a later install.
      const hasLostCopy = completed.hasLostCopy || (canConfirmAbsence && copy?.place !== "account");
      const matches = !store.isStale && copy?.place === "account" && copy.source === build.source &&
        (completed.installation ? key === completed.installation : !hasLostCopy && copy.commit === build.commit);
      put({ ...request, completed: { ...completed, order: listOrder, hasLostCopy,
        sourceMark: matches && listedSource?.mark.kind === "value" ? listedSource.mark.value : undefined,
        sourcesMark: inventory?.sourcesMark.kind === "value" ? inventory.sourcesMark.value : undefined,
        installation: completed.installation ?? (matches ? key : undefined) } });
    },
    // An end can reach all windows without an intervening active row.
    // Retire a reading taken before this end and ask once across windows.
    recheck(request: AppRequest, end: string) {
      if (byId.get(request.build.id) !== request || renewed.get(request) === end) return;
      checks.get(request)?.stop.abort();
      const next = { ...request };
      renewed.set(next, end);
      put(next);
    },
    // Share one fresh reading until the last interested page leaves.
    verify(request: AppRequest, call: typeof callService, ready: () => void) {
      if (byId.get(request.build.id) !== request) return;
      let check = checks.get(request);
      if (!check) {
        const stop = new AbortController();
        const readers = new Set<() => void>();
        check = { stop, readers };
        checks.set(request, check);
        freshWatch(call, stop.signal, result => {
          checks.delete(request);
          if (result.kind === "done" && !busy(result.value.jobs, request.build.id)) readers.forEach(read => read());
        });
      }
      check.readers.add(ready);
      return () => {
        check.readers.delete(ready);
        if (!check.readers.size && checks.get(request) === check) {
          checks.delete(request);
          check.stop.abort();
        }
      };
    },
    close() {
      scope.abort();
      scope = new AbortController();
      checks.forEach(check => check.stop.abort());
      checks.clear();
      byId.clear();
      all = [];
    },
  };
}

// What says that the person has a copy already: List shows it, and no offer would help.
const HAS_COPY: readonly string[] = ["AlreadyInstalled", "OtherSource", "InImage"];

export const useStoreActions = controller(function useStoreActions(
  store: StoreInventoryController, source: StoreJobsSource, call: typeof callService,
): StoreActionsController {
  const { inventory, selectedId, page, restartCheckId, isLoading, failure, rereadLocal, recheckLocal, lookAgain } = store;
  const snapshot = useSystemValue(source);
  const jobs = snapshot.kind === "value" ? snapshot.value.jobs : undefined;
  const id = page?.selection.id ?? restartCheckId;
  const isCurrent = page?.isCurrent;
  const { requests } = source;
  const affected = useRef<Set<string> | { except?: string }>(new Set());
  const subscribe = useCallback((notify: () => void) => requests.subscribe(settled => {
    if (settled) {
      const pending = affected.current;
      if (pending instanceof Set) pending.add(settled);
      else if (pending.except === settled) pending.except = undefined;
    }
    notify();
  }), [requests]);
  const request = useSyncExternalStore(subscribe, () => selectedId ? requests.get(selectedId) : undefined);
  const jobId = request?.reply.kind === "done" ? request.reply.value.job : undefined;
  const job = request?.completed?.job ?? request?.failed ?? (jobId ? jobs?.find(item => item.job === jobId) : undefined);
  const isBusy = !id || !jobs || busy(jobs, id);

  // A completion may be the first we hear about work from another window.
  // Compare only the last Watch and collect affected apps until List starts.
  const ended = useRef<Set<string> | undefined>(undefined);
  const beforeSharedChange = useRef(0);
  const interruptions = useRef(0);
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
      if (!finished(item)) continue;
      next.add(item.job);
      // A failure is kept with its request: it is still said when the person comes
      // back to the page, also after Watch no longer names the job (T3094).
      const asked = item.step === "failed" && item.appId.kind === "value" ? requests.get(item.appId.value) : undefined;
      if (asked && !asked.failed && asked.reply.kind === "done" && asked.reply.value.job === item.job) {
        requests.revise(asked, { failed: item });
      }
      if (ended.current?.has(item.job)) continue;
      // A round can skip an open app without posting a job for it.
      // Either change can land during List, even before our first Watch.
      const round = item.kind === "updateAll" && item.appId.kind === "missing" && item.appId.reason === "many";
      if (round || mayChangeSharedParts(item)) beforeSharedChange.current = lastListStarted();
      if (item.appId.kind !== "value") continue;
      if (ended.current && item.appId.value === id && request?.isPending && request.reply.kind === "unknown") {
        requests.recheck(request, item.job);
      }
      if (pending instanceof Set) pending.add(item.appId.value);
      else if (pending.except === item.appId.value) pending.except = undefined;
    }
    ended.current = next;
    const missedChange = page?.installed && store.listOrder <= beforeSharedChange.current;
    const needsCheck = id && (missedChange || (pending instanceof Set ? pending.has(id) : pending.except !== id));
    // A retired offer cannot authorize another press, but the job still
    // finishes. Include both windows even if a pre-completion List is pending.
    if (request?.kind === "install" && request.isPending && job?.step === "done" &&
        job.kind === "install" && job.appId.kind === "value" && job.appId.value === request.build.id &&
        job.source === request.build.source) {
      requests.revise(request, { isPending: false, completed: { job, order: lastListStarted(), hasLostCopy: false } });
      reconcile();
      return;
    }
    const shouldRead = needsCheck && (!!restartCheckId || isCurrent?.());
    if (shouldRead && request?.isPending && job && finished(job)) {
      requests.revise(request, { isPending: false });
      // The person's own install that ended without the app, or their removal: the
      // source is asked again, so that Install follows from permissions read anew
      // (T3051, T3074, T3094).
      const lacksApp = job.step === "cancelled" || (job.step === "failed" && !HAS_COPY.includes(job.error));
      if (request.kind === "install" ? lacksApp : request.kind === "remove" && job.step === "done") {
        affected.current = new Set();
        lookAgain();
      } else reconcile();
    } else if ((didReconnect && !id) || (shouldRead && !request?.isPending)) {
      reconcile();
    } else if (pending instanceof Set && pending.size > (inventory?.apps.length ?? jobs.length)) {
      // New installs need not be in our inventory. Bound the set by that
      // inventory, keeping only an unaffected current page on overflow.
      affected.current = { except: needsCheck ? undefined : id };
    }
  }, [source, jobs, id, inventory, page?.installed, store.listOrder, request, job, restartCheckId, isCurrent, reconcile, recheckLocal, lookAgain, requests]);

  // Watch samples the whole account. A short start and exit may show
  // up only in List, so compare both readings, even on an unchanged Watch.
  const mark = snapshot.kind === "value" ? snapshot.value.openMark : undefined;
  const now = mark?.kind === "value" ? mark.value : undefined;
  const listed = inventory?.openMark.kind === "value" ? inventory.openMark.value : undefined;
  const watching = sourcesMark(snapshot);
  const saved = inventory?.sourcesMark.kind === "value" ? inventory.sourcesMark.value : undefined;
  const sourceCheck = useRef<"waiting" | "known" | "checked">("waiting");
  const lostMark = (reading: SystemValue<AppJobs>) =>
    reading.kind === "value" && reading.value.sourcesMark.kind === "missing" &&
    (sourceCheck.current === "known" || (sourceCheck.current === "waiting" && saved !== undefined));
  const previous = useRef<{ now?: string; listed?: string; watching?: string; saved?: string; failed: boolean } | undefined>(undefined);
  useLayoutEffect(() => {
    // Either List or Watch can supply the first known mark. Wait for
    // both before consuming a missing one. Reconnection already rereads.
    if (watching !== undefined) sourceCheck.current = "known";
    else if (snapshot.kind !== "value" && source.interruptions) sourceCheck.current = "checked";
    const last = previous.current;
    // Let a pending read (including a job check above) answer first.
    if (isLoading) {
      if (last?.failed) previous.current = undefined;
      return;
    }
    if (!failure && !store.isCurrent()) return;
    previous.current = { now: selectedId ? now : undefined, listed, watching, saved, failed: !!failure };
    const lost = lostMark(snapshot);
    if (snapshot.kind === "value" && watching === undefined) sourceCheck.current = "checked";
    if (lost) {
      recheckLocal();
    } else if (failure) {
      if (last?.failed && ((watching !== undefined && last.watching !== watching) ||
          (selectedId && now !== undefined && last.now !== now))) recheckLocal();
    } else if (disagrees(watching, saved, last?.watching, last?.saved) ||
        (selectedId && disagrees(now, listed, last?.now, last?.listed))) {
      recheckLocal();
    }
  }, [selectedId, now, listed, watching, saved, snapshot, source, isLoading, failure, store.isCurrent, recheckLocal]);

  // No aggregate mark: List can still prove individual sources. A known
  // mismatch retires the old page, including a press before React runs.
  const disconnected = source.interruptions;
  const stale = (watching !== undefined && saved !== undefined && watching !== saved) ||
    (disconnected > 0 && snapshot.kind !== "value");
  const catalogs = {
    isStale: stale,
    isCurrent: () => {
      const live = current(source);
      return !stale && source.interruptions === disconnected && sourcesMark(live) === watching && !lostMark(live);
    },
  };

  useLayoutEffect(() => {
    // Remember even a List ahead of Watch. An older reply must not
    // restore confidence in a source that a newer reading replaced.
    if (request?.completed && !isLoading) {
      requests.observe(request, store, store.isCurrent() && catalogs.isCurrent());
    }
  }, [request, isLoading, requests, store, catalogs]);

  // A missing row is normal just after acceptance. Check again if it
  // disappears or the page, inventory or connection is renewed.
  const reading = useMemo(() => ({}), [snapshot.kind, id, inventory, job?.job]);
  const started = useRef(new WeakMap<AppRequest["build"], object>());
  useEffect(() => {
    if (!request?.isPending || !isCurrent?.()) return;
    if (request.reply.kind === "sending") {
      if (!started.current.has(request.build)) started.current.set(request.build, reading);
      return;
    }
    const finish = () => {
      requests.revise(request, { isPending: false });
      // Refused by the call itself because the offer had changed (T3094).
      if (request.kind === "install" && request.reply.kind === "failed" &&
          appsServiceError(request.reply.error) === "Changed") {
        // In place of the local reread that a settled request asks for.
        affected.current = new Set();
        lookAgain();
      }
    };
    if (request.reply.kind === "unknown" || (jobId && !job && started.current.get(request.build) !== reading)) {
      if (isBusy) return;
      return requests.verify(request, call, () => {
        const live = current(source);
        if (isCurrent() && live.kind === "value" && !busy(live.value.jobs, request.build.id)) finish();
      });
    }
    // Watch can report the end before the start call answers.
    if (!jobId || (job && finished(job))) finish();
  }, [request, jobId, job, isBusy, reading, source, call, isCurrent, requests, lookAgain]);

  // Taking either Update or Remove must also retire the other action
  // before React renders the pending request.
  const ready = useRef<StoreActionsController | undefined>(undefined);
  const take = () => {
    if (ready.current !== actions || !isCurrent?.() || current(source) !== snapshot ||
        !id || requests.get(id) !== request) return;
    ready.current = undefined;
    return requests.signal;
  };
  function start(app: AppRequest["build"],
    operation: { kind: "install" } | { kind: "update" | "remove"; installations: readonly string[] }) {
    const signal = take();
    if (!signal) return;
    const { kind } = operation;
    const build = { id: app.id, source: app.source, commit: app.commit };
    const reviewedMark = kind === "install" && page?.source?.mark.kind === "value" ? page.source.mark.value : undefined;
    started.current.set(build, reading);
    const named = kind === "install" && offer?.name.kind === "value" ? offer.name.value : undefined;
    const about = { kind, build, reviewedMark, name: named, selection: kind === "install" ? page?.selection : undefined };
    requests.put({ ...about, reply: { kind: "sending" }, isPending: true });
    const result = operation.kind === "install" ? call(appsService.install, build, { signal }) :
      call(appsService[operation.kind], { id: build.id, installations: operation.installations }, { signal });
    void result.then(reply => {
      if (signal.aborted) return;
      const error = reply.kind === "failed" && appsServiceError(reply.error);
      const isPending = reply.kind === "done" || reply.kind === "unknown" || error === "Changed" || error === "InImage" ||
        (kind === "install" ? error === "AlreadyInstalled" || error === "OtherSource" : error === "NotInstalled") ||
        (kind === "update" && (error === "SourceOff" || error === "UnknownSource"));
      requests.put({ ...about, reply, isPending });
    });
  }

  const offer = page?.offered?.kind === "done" ? page.offered.value : undefined;
  const canStart = store.canManage && !request?.isPending && !isBusy && !stale;
  // The image owns this decision. A job refusal may refer to a required
  // runtime or extension, so keep it with the specific build that failed.
  const refused = request?.kind === "install" && !page?.installed && request.build.id === id;
  const reservation: StoreActionsController["reservation"] =
    offer?.can === "Reserved" || (refused && request.reply.kind === "failed" && appsServiceError(request.reply.error) === "Reserved")
      ? "app"
      : refused && job?.step === "failed" && job.error === "Reserved" &&
        page?.selection.offer?.source === request.build.source && (!offer || offer.commit === request.build.commit)
        ? "package" : undefined;
  const canInstall = canStart && !reservation && inventory?.imageApps === "known" &&
    page?.source?.isOn && !page.installed && offer?.can === "yes";
  const install = canInstall ? () => start(offer, { kind: "install" }) : undefined;

  // The account copy can be removed even if the system inventory is
  // incomplete or the source is off. Never take just one of its branches.
  const copy = page?.installed;
  const access = page?.access;
  const hasChanged = access?.kind === "changed" || page?.offered?.kind === "changed" ||
    (access?.kind === "failed" && appsServiceError(access.error) === "UnknownApp");
  const installations = canStart && !hasChanged && copy?.place === "account" && copy.source && copy.commit &&
    (!page?.selection.offer || page.selection.offer.source === copy.source) &&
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
  const canCancel = store.canManage && request?.kind === "install" && request.isPending &&
    (!request.cancelReply || request.cancelReply.kind === "notSent") && job?.kind === "install" && job.by === "person" &&
    job.appId.kind === "value" && job.appId.value === request.build.id &&
    job.source === request.build.source && page?.source?.name === job.source &&
    page.offered?.kind !== "changed" && (commit === undefined || commit === request.build.commit) &&
    (job.step === "waiting" || job.step === "preparing" || job.step === "downloading");
  const cancel = canCancel ? () => {
    const signal = take();
    if (!signal) return;
    requests.revise(request, { cancelReply: { kind: "sending" } });
    void call(appsService.cancel, { job: job.job }, { signal }).then(cancelReply => {
      if (!signal.aborted) requests.revise(request, { cancelReply });
    });
  } : undefined;
  const restart = page?.installed?.needsRestart;
  const needsRestart = now !== undefined && now === listed && !store.isStale && restart?.kind === "value"
    ? restart.value : undefined;
  const result = request?.completed;
  const agrees = watching === undefined || result?.sourcesMark === undefined || watching === result.sourcesMark;
  // Keep the job outcome even when a peer disputes the source comparison.
  const installSource: InstallSource | undefined = result && (jobs && agrees && !stale && !store.isStale &&
    request.reviewedMark && result.sourceMark &&
    store.permitsSource?.(result.order, request.build.source, result.sourceMark) !== false
    ? result.sourceMark === request.reviewedMark ? "verified" : "changed"
    : "unknown");
  const actions = { catalogs, request, job, installSource, needsRestart, reservation, install, update, remove, cancel };
  useLayoutEffect(() => {
    ready.current = actions;
    return () => { ready.current = undefined; };
  });
  return actions;
});
