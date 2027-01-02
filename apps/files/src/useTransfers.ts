import { isDeepStrictEqual } from "node:util";
import { useCallback, useLayoutEffect, useMemo, useSyncExternalStore } from "react";
import { tellReaders } from "@rouge-kit/live-query";
import { controller } from "@rouge-kit/react";
import { combinedRate, isMeasuringRate, SAMPLE_MS } from "./transferProgress.ts";
import type { SavedTransfer } from "./transferRequests.ts";
import type { QueuedTransfer, QueueSnapshot, TransferQueue, TransferResult } from "./transferQueue.ts";

// The caller owns the grouping. Omit it for the summary across every window.
type Group = { readonly only: string } | { readonly except: ReadonlySet<string> };
type Includes = (id: string) => boolean;

// Evidence has no action identity, conflict proposal or running rate.
// A claim alone says nothing about whether the destination was published.
export interface TransferEvidence extends Pick<SavedTransfer, "request" | "progress" | "result"> {
  readonly status: "unstarted" | "uncertain" | "answered";
  /** An earlier run's folder copy that was cut off: what it made is still there, not whole. */
  readonly isCutFolder?: true;
}

interface Reading extends QueueSnapshot {
  readonly evidence?: readonly TransferEvidence[];
}

export interface TransfersController extends Reading {
  readonly isMeasuring: boolean;
}

interface View {
  includes?: Includes;
}

function liveRow(saved: SavedTransfer, row: QueuedTransfer | undefined): QueuedTransfer | undefined {
  if (!saved.isCurrentSession) return;
  const { request, progress, result, state } = saved;
  if (!row || row.attempt !== request.attempt || row.operation !== request.operation ||
      row.source !== request.source || row.destination !== request.destination ||
      row.name !== request.name || row.targetName !== request.targetName) return;
  // Retain the engine's exact result and proposal for the live actions
  // only when they correspond to the answer on disk.
  if (state === "answered") return result && JSON.stringify(row.result) === JSON.stringify(result) ? row : undefined;
  if (row.result || row.isQueued !== (state === "pending")) return;
  if (state === "pending") return row;
  const phase = progress?.phase ?? (request.operation === "move" ? "renaming" : "discovering");
  const completedBytes = progress?.completedBytes ?? 0;
  const totalBytes = progress?.totalBytes;
  const items = progress?.items;
  const byItems = progress?.byItems;
  if (row.phase === phase && row.completedBytes === completedBytes && row.totalBytes === totalBytes
    && row.items?.copied === items?.copied && row.items?.total === items?.total) return row;
  // A committed sample alone has no speed. Use a rate only while the
  // meter agrees with the count, phase and total on disk.
  const fraction = phase !== "copying" ? undefined
    : byItems ? byItems.fraction
      : totalBytes && totalBytes >= completedBytes ? completedBytes / totalBytes : undefined;
  return { ...row, phase, completedBytes, totalBytes, items, byItems, fraction, bytesPerSecond: undefined };
}

function same<T>(before: readonly T[] | undefined, next: readonly T[]) {
  return before?.length === next.length && next.every((item, i) => before[i] === item);
}

// How a folder copy that was cut off is said: as a stopped one, with the count last saved. The
// folder is made once the count is done, so one cut off before that has nothing to show.
function cutOff(progress: SavedTransfer["progress"]): TransferResult {
  if (!progress || progress.phase === "discovering") {
    return { kind: "canceled" };
  }
  const { items, item } = progress;
  return {
    kind: "canceled",
    folder: { copied: items?.copied ?? 0, total: items?.total, special: 0, failures: 0, missing: [], item },
  };
}

// With more rows than this, changes are no longer read one by one.
const MANY_ROWS = 300;

// The queue owns the jobs and the meter. Share one reading until the next
// change, even when several windows render at different points in a turn.
function readings(queue: TransferQueue) {
  const views = new Map<View, () => void>();
  let current: Reading | undefined;
  const evidenceFor = new WeakMap<SavedTransfer, TransferEvidence>();
  let stop: (() => void) | undefined;
  let timer: ReturnType<typeof setInterval> | undefined;

  const read = (): Reading => {
    const next = queue.snapshot();
    const store = queue.requests;
    if (!store) {
      for (const row of next.transfers) Object.freeze(row);
      Object.freeze(next.transfers);
      return Object.freeze(next);
    }
    const jobs = new Map(next.transfers.map(row => [row.id, row]));
    const transfers: QueuedTransfer[] = [];
    const records: TransferEvidence[] = [];
    for (const saved of store.read()) {
      const { request, state, progress, result } = saved;
      const live = liveRow(saved, jobs.get(request.id));
      if (live) {
        const old = current?.transfers[transfers.length];
        transfers.push(old && old.result === live.result && old.conflict === live.conflict && isDeepStrictEqual(old, live)
          ? old : Object.freeze(live));
      } else {
        let record = evidenceFor.get(saved);
        if (!record) {
          const status = state === "answered" ? "answered" : state === "claimed" ? "uncertain" : "unstarted";
          // A file's copy that was cut off leaves nothing behind. A folder's does.
          record = Object.freeze(status === "uncertain" && !saved.isCurrentSession
            && request.operation === "copy" && request.isFolder
            ? { request, status, progress, result: cutOff(progress), isCutFolder: true as const }
            : { request, status, progress, result });
          evidenceFor.set(saved, record);
        }
        records.push(record);
      }
    }
    const evidence = !records.length ? undefined :
      same(current?.evidence, records) ? current?.evidence : Object.freeze(records);
    if (current && current.quit === next.quit && current.evidence === evidence && same(current.transfers, transfers)) {
      return current;
    }
    return Object.freeze({ transfers: Object.freeze(transfers), evidence,
      bytesPerSecond: combinedRate(transfers), quit: next.quit });
  };
  const get = () => current ??= read();
  const needsClock = () => current && current.quit?.phase !== "ended" && current.transfers.some(row => {
    if (!isMeasuringRate(row) && !row.bytesPerSecond) return false;
    for (const view of views.keys()) {
      if (!view.includes || view.includes(row.id)) return true;
    }
    return false;
  });
  const schedule = () => {
    if (views.size && needsClock()) {
      timer ??= setInterval(() => refresh(true), SAMPLE_MS);
    } else if (timer !== undefined) {
      clearInterval(timer);
      timer = undefined;
    }
  };
  // Reading costs more with every row. While it is slow, changes are read together, so that the
  // reading stays a small share of the time however many files there are.
  let cost = 0;
  let readAt = 0;
  let later: ReturnType<typeof setTimeout> | undefined;
  const refresh = (clockOnly = false) => {
    if (!views.size || later !== undefined) return;
    const wait = (current ? current.transfers.length + (current.evidence?.length ?? 0) : 0) > MANY_ROWS
      ? readAt + Math.min(Math.max(cost * 10, 50), 2000) - performance.now() : 0;
    if (wait > 0) {
      later = setTimeout(() => {
        later = undefined;
        readAt = -Infinity;
        refresh();
      }, wait);
      return;
    }
    const began = performance.now();
    const next = read();
    readAt = performance.now();
    cost = readAt - began;
    if (next === current) {
      schedule();
      return;
    }
    // Without a progress report the meter may still be waiting for its
    // first full second. Don't redraw the same measurement on every tick.
    if (clockOnly && !queue.requests && current?.transfers.every((row, i) => row.bytesPerSecond === next.transfers[i].bytesPerSecond)) {
      return;
    }
    current = next;
    schedule();
    tellReaders(views.values());
  };
  const regroup = () => {
    // A copy that was outside every visible group may have stalled.
    if (views.size && timer === undefined && needsClock()) refresh();
    else schedule();
  };
  const subscribe = (view: View, notify: () => void) => {
    views.set(view, notify);
    if (!stop) {
      stop = queue.subscribeReadings(() => refresh());
      // The queue may have changed between render and the first subscription.
      current = read();
      schedule();
    } else {
      regroup();
    }
    return () => {
      views.delete(view);
      if (!views.size) {
        stop?.();
        stop = undefined;
        current = undefined;
        clearTimeout(later);
        later = undefined;
      }
      schedule();
    };
  };
  return { get, subscribe, regroup };
}

const sources = new WeakMap<TransferQueue, ReturnType<typeof readings>>();

export function transferReadings(queue: TransferQueue) {
  let source = sources.get(queue);
  if (!source) {
    source = readings(queue);
    sources.set(queue, source);
  }
  return source;
}

export const useTransfers = controller(function useTransfers(queue: TransferQueue, group?: Group): TransfersController {
  const source = transferReadings(queue);
  const only = group && "only" in group ? group.only : undefined;
  const except = group && "except" in group ? group.except : undefined;
  const includes = useMemo(() => only !== undefined ? (id: string) => id === only
    : except ? (id: string) => !except.has(id) : undefined, [only, except]);
  // Changing groups must not tear down the last subscription. Only committed
  // groups keep the shared clock running.
  const view = useMemo<View>(() => ({}), [source]);
  useLayoutEffect(() => {
    view.includes = includes;
    source.regroup();
  }, [view, includes, source]);
  const subscribe = useCallback((notify: () => void) => source.subscribe(view, notify), [source, view]);
  const snapshot = useSyncExternalStore(subscribe, source.get);
  const evidence = useMemo(() => includes && snapshot.evidence
    ? Object.freeze(snapshot.evidence.filter(row => includes(row.request.id))) : snapshot.evidence,
    [snapshot.evidence, includes]);
  return useMemo(() => {
    const transfers: QueuedTransfer[] = [];
    for (const row of snapshot.transfers) {
      if (includes && !includes(row.id)) continue;
      // Only a conflict has an editable target. Its result still identifies
      // the same attempt for the queue's actions in every window.
      transfers.push(row.phase === "conflict" ? { ...row } : row);
    }
    const bytesPerSecond = includes ? combinedRate(transfers) : snapshot.bytesPerSecond;
    return { transfers, evidence, bytesPerSecond, isMeasuring: transfers.some(isMeasuringRate), quit: snapshot.quit };
  }, [snapshot, includes, evidence]);
});
