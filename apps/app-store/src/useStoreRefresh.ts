import { useContext, useEffectEvent, useLayoutEffect, useMemo, useState, useSyncExternalStore } from "react";
import { addWindowSignalListener, controller, SurfaceContext } from "@rouge-kit/react";
import { appsService, current, type AppSource, type followService } from "@rouge-kit/system";
import { catalogMarks } from "./listings.ts";
import type { StoreActionsController } from "./useStoreActions.ts";
import type { StoreInventoryController, StoreMode } from "./useStoreInventory.ts";
import type { StoreJobsSource } from "./useStoreJobs.ts";

type Refresh = NonNullable<StoreInventoryController["refreshState"]>;
type Origin = { readonly mark: string; readonly since: number };
type Report = { readonly origin: Origin; readonly refresh: Refresh };
type Reader = {
  readonly reread: () => void;
  readonly check: () => void;
  readonly show: (state: Report | undefined) => void;
};

function needsSupplier(source: AppSource) {
  if (source.catalogue.kind === "missing") return true;
  const supplier = source.catalogue.value.sourceMark;
  return supplier.kind !== "value" || source.mark.kind !== "value" || supplier.value !== source.mark.value;
}

function agrees(source: AppSource, sources: readonly AppSource[]) {
  const other = sources.find(row => row.name === source.name);
  const marks = catalogMarks(source);
  const current = other && catalogMarks(other);
  // Both windows can agree on the pending source before it has a
  // usable catalog. That still permits a press for that source.
  if (!marks && !current) return source.isOn && !!other?.isOn &&
    source.mark.kind === "value" && other.mark.kind === "value" && source.mark.value === other.mark.value &&
    source.catalogueFetch === other.catalogueFetch;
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
  let recheck: { key: string; timer: ReturnType<typeof setTimeout>; watch?: object } | undefined;

  function needsCheck() {
    return !!recheck && !active.size && current(jobs).kind === "value";
  }

  function checkLists() {
    if (needsCheck()) readers.forEach(reader => reader.check());
  }

  // List owns unmetered fetches, so one that went wrong is tried again
  // by another List. A missing fetch state can also mean a metered source
  // is still in its five-minute cooldown. Keep the spent timer until the
  // unresolved sources change to avoid polling.
  function schedule(sources: readonly AppSource[], watch: object) {
    const missing = sources.filter(row => row.isOn && row.catalogueFetch !== "metered" && needsSupplier(row));
    const key = missing.length ? JSON.stringify(missing.map(row => [row.name, row.mark]).sort()) : undefined;
    if (key === recheck?.key) {
      if (recheck && recheck.watch !== watch) recheck.watch = undefined;
      return;
    }
    clearTimeout(recheck?.timer);
    recheck = undefined;
    if (key) {
      const timer = setTimeout(() => {
        if (recheck?.timer === timer) checkLists();
      }, 5 * 60_000);
      recheck = { key, timer, watch };
    }
  }

  function publish(next?: Report) {
    report = next;
    for (const reader of readers) reader.show(next);
  }

  function start(source: string, origin: Origin) {
    if (mode !== "manage" || active.has(source)) return;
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
    needsCheck,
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
        clearTimeout(recheck?.timer);
        recheck = undefined;
        report = undefined;
        latest = 0;
        observed = [];
      };
    },
    observe(order: number, sources: readonly AppSource[]) {
      const snapshot = current(jobs);
      if (snapshot.kind !== "value") return;
      if (seen.has(sources)) {
        // A changed sources_mark already invalidates List in useStoreActions.
        // Also take the next Watch that leaves that mark unchanged.
        if (recheck?.watch && recheck.watch !== snapshot.value) {
          recheck.watch = undefined;
          checkLists();
        }
        return;
      }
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
        // A replacement needs a fresh List after any ongoing Refresh.
        const pending = active.get(name);
        if (pending && pending.mark !== mark.value) continue;
        if (origins.get(name)?.mark !== mark.value) {
          origins.set(name, { mark: mark.value, since: order });
        }
      }
      if (mode === "manage") schedule(sources, snapshot.value);
      if (report && origins.get(report.refresh.source) !== report.origin) publish();
      pages.forEach(notify => notify());
    },
    press(order: number, source: AppSource) {
      const origin = origins.get(source.name);
      const row = observed.find(item => item.name === source.name);
      if (origin && order >= origin.since && source.isOn && source.mark.kind === "value" &&
          row?.isOn && row.mark.kind === "value" && row.mark.value === origin.mark &&
          row.catalogueFetch === source.catalogueFetch &&
          source.mark.value === origin.mark && current(jobs).kind === "value") start(source.name, origin);
    },
  };
}

// Every window passes the same owner here and to useStoreInventory.
// Use this view for catalog rows, icons and Refresh. Keep the original
// inventory for job reconciliation, installed apps and source settings.
export const useStoreRefresh = controller(function useStoreRefresh(
  store: StoreInventoryController, catalogs: StoreActionsController["catalogs"], shared: ReturnType<typeof storeRefreshes>,
  listen: typeof addWindowSignalListener = addWindowSignalListener,
): StoreInventoryController {
  const [report, show] = useState<Report>();
  const { inventory, listOrder, recheckLocal, isCurrent } = store;
  const surface = useContext(SurfaceContext);
  // An app's page has its presses off while List is read, so it is not read again there only
  // because a source could not be fetched.
  const check = useEffectEvent(() => {
    const isWaiting = !!store.selectedId && !!inventory?.sources.some(row =>
      row.catalogueFetch === "offline" || row.catalogueFetch === "failed");
    if (!isWaiting && isCurrent() && catalogs.isCurrent()) recheckLocal();
  });
  useLayoutEffect(() => shared.join({ show, reread: recheckLocal, check }), [shared, recheckLocal]);
  useLayoutEffect(() => {
    if (!surface) return;
    let wasBlurred = false;
    return listen(({ kind }) => {
      if (kind === "blur") wasBlurred = true;
      if (kind === "focus" && wasBlurred) {
        wasBlurred = false;
        if (shared.needsCheck()) check();
      }
    }, surface);
  }, [surface, shared, listen]);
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
