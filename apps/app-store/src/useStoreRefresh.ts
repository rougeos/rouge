import { useLayoutEffect, useMemo, useState, useSyncExternalStore } from "react";
import { controller } from "@rouge-kit/react";
import { appsService, current, type AppSource, type followService } from "@rouge-kit/system";
import { catalogMarks } from "./listings.ts";
import type { StoreActionsController } from "./useStoreActions.ts";
import type { StoreInventoryController, StoreMode } from "./useStoreInventory.ts";
import type { StoreJobsSource } from "./useStoreJobs.ts";

type Refresh = NonNullable<StoreInventoryController["refreshState"]>;
type Origin = { readonly mark: string; readonly since: number; hasAttempted: boolean };
type Report = { readonly origin: Origin; readonly refresh: Refresh };
type Reader = { readonly reread: () => void; readonly show: (state: Report | undefined) => void };

function needsSupplier(source: AppSource) {
  if (source.catalogue.kind === "missing") return source.catalogue.reason === "never-fetched";
  const supplier = source.catalogue.value.sourceMark;
  return supplier.kind !== "value" || source.mark.kind !== "value" || supplier.value !== source.mark.value;
}

function agrees(source: AppSource, sources: readonly AppSource[]) {
  const other = sources.find(row => row.name === source.name);
  const marks = catalogMarks(source);
  const current = other && catalogMarks(other);
  return !!marks && current?.source === marks.source && current.catalog === marks.catalog &&
    (other?.branch.kind === "value" ? other.branch.value : "") ===
    (source.branch.kind === "value" ? source.branch.value : "");
}

// One instance for the Store opening. Only List can confirm a supplier.
// The service joins concurrent requests by name, even across an address change.
export function storeRefreshes(jobs: StoreJobsSource, follow: typeof followService, mode: StoreMode) {
  const readers = new Set<Reader>();
  const seen = new WeakSet<readonly AppSource[]>();
  const origins = new Map<string, Origin>();
  const active = new Map<string, { mark: string; request: AbortController }>();
  const pages = new Set<() => void>();
  let latest = 0;
  let observed: readonly AppSource[] = [];
  let report: Report | undefined;

  function publish(next?: Report) {
    report = next;
    for (const reader of readers) reader.show(next);
  }

  function start(source: string, origin: Origin) {
    if (mode !== "manage" || active.has(source)) return;
    origin.hasAttempted = true;
    const request = new AbortController();
    active.set(source, { mark: origin.mark, request });
    pages.forEach(notify => notify());
    const show = (status: Refresh["status"]) => {
      if (origins.get(source) === origin && !request.signal.aborted) {
        publish({ origin, refresh: { source, status } });
      }
    };
    show({ kind: "following" });
    void follow(appsService.refresh, { source }, {
      signal: request.signal,
      onProgress: progress => {
        if (progress.step !== "done") show({ kind: "following", progress });
      },
    }).then(result => {
      if (request.signal.aborted) return;
      active.delete(source);
      show(result.kind !== "done" ? result : result.value.step === "done"
        ? { kind: "done", value: result.value }
        : { kind: "unknown", reason: "unreadable" });
      request.abort();
      // Also after failure or a replacement. A new supplier needs its own
      // fresh List before it may start a fetch under the same name.
      for (const reader of readers) reader.reread();
      pages.forEach(notify => notify());
    });
  }

  return {
    subscribe(notify: () => void) {
      pages.add(notify);
      return () => { pages.delete(notify); };
    },
    // Another window may already see the replacement before Watch samples it.
    permits(order: number, name: string, mark: string) {
      // A late disagreement can retire even the latest-started List.
      return !active.has(name) && (order > latest ||
        observed.some(row => row.name === name && row.isOn && row.mark.kind === "value" && row.mark.value === mark));
    },
    observed: () => observed,
    accepts(order: number, source: AppSource) {
      const marks = catalogMarks(source);
      if (!marks) return true;
      const fetching = active.get(source.name);
      if (fetching && fetching.mark !== marks.source) return false;
      return order > latest || agrees(source, observed);
    },
    join(reader: Reader) {
      readers.add(reader);
      reader.show(report);
      return () => {
        readers.delete(reader);
        if (readers.size) return;
        for (const { request } of active.values()) request.abort();
        active.clear();
        origins.clear();
        report = undefined;
        latest = 0;
        observed = [];
      };
    },
    observe(order: number, sources: readonly AppSource[]) {
      if (current(jobs).kind !== "value" || seen.has(sources)) return;
      seen.add(sources);
      if (order < latest) {
        // A delayed answer cannot replace or start a fetch for a newer
        // source. Neither answer proves which was sampled last.
        const common = observed.filter(source => agrees(source, sources));
        if (common.length !== observed.length) {
          observed = common;
          pages.forEach(notify => notify());
        }
        return;
      }
      latest = order;
      observed = sources;
      const enabled = new Set(sources.filter(source => source.isOn).map(source => source.name));
      for (const name of origins.keys()) if (!enabled.has(name)) origins.delete(name);
      for (const source of sources) {
        if (!source.isOn || source.mark.kind !== "value") continue;
        const { name, mark } = source;
        // Two overlapping Lists can disagree on the source. Do not
        // forget the pending attempt before its post-refresh List.
        const pending = active.get(name);
        if (pending && pending.mark !== mark.value) continue;
        let origin = origins.get(name);
        if (!origin || origin.mark !== mark.value) {
          origin = { mark: mark.value, since: order, hasAttempted: false };
          origins.set(name, origin);
        }
        // A List taken during an attempt cannot rearm it. A fetch state
        // also means List owns the attempt, including when it is waiting
        // for consent. Refresh would allow a metered download (T2729).
        if (pending || source.catalogueFetch !== undefined) origin.hasAttempted = true;
        else if (!needsSupplier(source)) origin.hasAttempted = false;
        else if (!origin.hasAttempted) start(name, origin);
      }
      if (report && origins.get(report.refresh.source) !== report.origin) publish();
      pages.forEach(notify => notify());
    },
    press(order: number, source: AppSource) {
      const origin = origins.get(source.name);
      if (origin && order >= origin.since && source.isOn && source.mark.kind === "value" &&
          source.mark.value === origin.mark && current(jobs).kind === "value") start(source.name, origin);
    },
  };
}

// Every window passes the same owner here and to useStoreInventory.
// Use this view for catalog rows, icons and Refresh. Keep the original
// inventory for job reconciliation, installed apps and source settings.
export const useStoreRefresh = controller(function useStoreRefresh(
  store: StoreInventoryController, catalogs: StoreActionsController["catalogs"], shared: ReturnType<typeof storeRefreshes>,
): StoreInventoryController {
  const [report, show] = useState<Report>();
  const { inventory, listOrder, rereadLocal, isCurrent } = store;
  useLayoutEffect(() => shared.join({ show, reread: rereadLocal }), [shared, rereadLocal]);
  useLayoutEffect(() => {
    if (inventory && isCurrent() && catalogs.isCurrent()) shared.observe(listOrder, inventory.sources);
  }, [shared, inventory, listOrder, isCurrent, catalogs]);
  const refresh = (name: string) => {
    const source = inventory?.sources.find(item => item.name === name);
    if (source && isCurrent() && catalogs.isCurrent()) shared.press(listOrder, source);
  };
  const item = report && inventory?.sources.find(source => source.name === report.refresh.source);
  const refreshState = report && item?.isOn && item.mark.kind === "value" &&
    listOrder >= report.origin.since && item.mark.value === report.origin.mark ? report.refresh : undefined;
  // Only the two search readers use this projection. The original List
  // remains intact for updates and source settings.
  const observed = useSyncExternalStore(shared.subscribe, shared.observed);
  const visible = useMemo(() => {
    if (!inventory) return inventory;
    const sources = inventory.sources.filter(source => shared.accepts(listOrder, source));
    return sources.length === inventory.sources.length ? inventory : { ...inventory, sources };
  }, [inventory, shared, listOrder, observed]);
  const canSelect = () => isCurrent() && !!visible &&
    visible.sources.every(source => shared.accepts(listOrder, source));
  return { ...store, inventory: visible, isCurrent: canSelect, refresh, refreshState };
});
