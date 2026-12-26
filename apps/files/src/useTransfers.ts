import { useCallback, useLayoutEffect, useMemo, useSyncExternalStore } from "react";
import { tellReaders } from "@rouge-kit/live-query";
import { controller } from "@rouge-kit/react";
import { combinedRate, isMeasuringRate, SAMPLE_MS } from "./transferProgress.ts";
import type { QueuedTransfer, QueueSnapshot, TransferQueue } from "./transferQueue.ts";

// The caller owns the grouping. Omit it for the summary across every window.
type Group = { readonly only: string } | { readonly except: ReadonlySet<string> };
type Includes = (id: string) => boolean;

export interface TransfersController extends QueueSnapshot {
  readonly isMeasuring: boolean;
}

interface View {
  includes?: Includes;
}

// The queue owns the jobs and the meter. Share one reading until the next
// change, even when several windows render at different points in a turn.
function readings(queue: TransferQueue) {
  const views = new Map<View, () => void>();
  let current: QueueSnapshot | undefined;
  let stop: (() => void) | undefined;
  let timer: ReturnType<typeof setInterval> | undefined;

  const read = () => {
    const next = queue.snapshot();
    for (const row of next.transfers) Object.freeze(row);
    Object.freeze(next.transfers);
    return Object.freeze(next);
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
  const refresh = (clockOnly = false) => {
    if (!views.size) return;
    const next = read();
    // Without a progress report the meter may still be waiting for its
    // first full second. Don't redraw the same measurement on every tick.
    if (clockOnly && current?.transfers.every((row, i) => row.bytesPerSecond === next.transfers[i].bytesPerSecond)) {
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
      stop = queue.subscribe(() => refresh());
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
  return useMemo(() => {
    const transfers: QueuedTransfer[] = [];
    for (const row of snapshot.transfers) {
      if (includes && !includes(row.id)) continue;
      // Only a conflict has an editable target. Its result still identifies
      // the same attempt for the queue's actions in every window.
      transfers.push(row.phase === "conflict" ? { ...row } : row);
    }
    const bytesPerSecond = includes ? combinedRate(transfers) : snapshot.bytesPerSecond;
    return { transfers, bytesPerSecond, isMeasuring: transfers.some(isMeasuringRate), quit: snapshot.quit };
  }, [snapshot, includes]);
});
