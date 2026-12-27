import { useCallback, useEffect, useLayoutEffect, useMemo, useReducer, useRef, useState, useSyncExternalStore } from "react";
import { controller } from "@rouge-kit/react";
import {
  appsService, callService, followService, type AppSource, type CatalogueRefresh, type InstalledApp, type InstalledApps, type ServiceResult,
} from "@rouge-kit/system";
import type { storeRefreshes } from "./useStoreRefresh.ts";
import { catalogMarks } from "./listings.ts";
import { useAppAccess, type AccessSelection, type AppAccessController } from "./useAppAccess.ts";

type Selection = Pick<AccessSelection, "id" | "offer"> & {
  /** Present for a catalog result. An explicit lookup by ID has no prior catalog. */
  readonly sourceMark?: string;
};
type Failure = Exclude<ServiceResult<InstalledApps>, { kind: "done" }>;

interface Refresh {
  readonly source: string;
  readonly status:
    | { readonly kind: "following"; readonly progress?: Exclude<CatalogueRefresh, { step: "done" }> }
    | ServiceResult<Extract<CatalogueRefresh, { step: "done" }>>;
}

export interface StoreInventoryController {
  /** Order the starts of local reads across windows, independent of reply order. */
  readonly listOrder: number;
  /** A single reader checks its own List. With several windows, pass the
   *  same shared refresh owner to every reader to check peer observations. */
  readonly permitsSource?: ReturnType<typeof storeRefreshes>["permits"];
  /** Only a fresh list supplies reports. Even a fresh list can lack system apps:
   *  absence is conclusive only when imageApps is "known". */
  readonly inventory: InstalledApps | undefined;
  /** Keep the current request visible while checking this page's inventory. */
  readonly selectedId: string | undefined;
  /** A new visit can share its first local read with a deferred job check. */
  readonly restartCheckId: string | undefined;
  readonly isLoading: boolean;
  readonly isStale: boolean;
  readonly failure: Failure | undefined;
  readonly page: {
    readonly selection: Selection;
    /** The chosen source may be missing, turned off, or different from the installed one. */
    readonly source: AppSource | undefined;
    readonly installed: InstalledApp | undefined;
    /** The source is enabled, but loading its offer would use the network. */
    readonly isLookDeferred: boolean;
    readonly offered: AppAccessController["offered"];
    readonly access: AppAccessController["installed"];
    /** Refresh and Reload retire a press even before the next render. */
    readonly isCurrent: () => boolean;
  } | undefined;
  /** A lost reply leaves the result unknown. The service can still be working. */
  readonly refreshState: Refresh | undefined;
  /** A search result can be pressed before the next render of a reload or refresh. */
  readonly isCurrent: () => boolean;
  /** Follow one source at a time. Switching stops only the previous watch. */
  readonly refresh: (source: string) => void;
  /** Retire the offer and recheck local state after an operation. */
  readonly rereadLocal: () => void;
  /** Explicitly reread the page, including the network Look if a source is selected. */
  readonly reload: () => void;
}

const noSubscription = () => () => {};
let nextList = 0;

// A List already in flight when a job ended cannot verify its result.
export function lastListStarted() {
  return nextList;
}

interface Read {
  readonly listOrder: number;
  readonly revision: number;
  readonly call: typeof callService;
  readonly inventory: InstalledApps | undefined;
  readonly failure: Failure | undefined;
}

export const useStoreInventory = controller(function useStoreInventory(
  selection: Selection | undefined,
  call: typeof callService = callService,
  follow: typeof followService = followService,
  shared?: ReturnType<typeof storeRefreshes>,
): StoreInventoryController {
  const [revision, advance] = useReducer((n: number) => n + 1, 0);
  const [last, setLast] = useState<Read>();
  useEffect(() => {
    const reading = new AbortController();
    const listOrder = ++nextList;
    void call(appsService.list, {}, { signal: reading.signal }).then(result => {
      if (reading.signal.aborted) return;
      if (result.kind === "done") {
        setLast({ listOrder, revision, call, inventory: result.value, failure: undefined });
      } else {
        setLast(previous => ({
          listOrder, revision, call, inventory: previous?.call === call ? previous.inventory : undefined, failure: result,
        }));
      }
    });
    return () => reading.abort();
  }, [call, revision]);

  const inventory = last?.call === call ? last.inventory : undefined;
  const [refreshState, setRefreshState] = useState<Refresh>();
  const watch = useRef<{ source: string; request: AbortController } | undefined>(undefined);
  useEffect(() => () => watch.current?.request.abort(), []);
  const isFollowing = refreshState?.status.kind === "following";

  // A job says which copies were open at completion. Retire the reading
  // on the first render of a new visit, before any action can use it.
  const id = selection?.id;
  const sourceName = selection?.offer?.source;
  const sourceMark = selection?.sourceMark;
  const [previous, setPrevious] = useState({ id, sourceName, revision });
  const changed = id !== previous.id || sourceName !== previous.sourceName;
  const restart = changed && id && previous.revision === revision && !isFollowing
    ? inventory?.apps.find(app => app.id === id)?.needsRestart : undefined;
  const restartCheckId = restart?.kind === "value" && restart.value ? id : undefined;
  useLayoutEffect(() => {
    if (changed || revision !== previous.revision) setPrevious({ id, sourceName, revision });
    if (restartCheckId) advance();
  }, [id, sourceName, revision, previous, changed, restartCheckId]);

  const isLoading = !!restartCheckId || last?.call !== call || last.revision !== revision;
  const failure = isLoading ? undefined : last.failure;
  // Reload belongs to one visit, including a failed or pending List. Returning
  // to the same offer must not revive an earlier menu action. Refresh still
  // requires a successful List, independent of which page is selected.
  const order = last?.listOrder ?? 0;
  const permitted = useCallback(() => !shared || sourceName === undefined || sourceMark === undefined ||
    shared.permits(order, sourceName, sourceMark), [shared, order, sourceName, sourceMark]);
  const visit = useMemo(() => ({ permitted, read: isLoading || failure ? undefined : last }),
    [call, revision, last, isLoading, failure, selection?.id, selection?.offer?.source, selection?.offer?.commit, sourceMark, permitted]);
  const currentVisit = useRef<typeof visit | undefined>(undefined);
  useLayoutEffect(() => {
    currentVisit.current = visit;
    return () => { currentVisit.current = undefined; };
  }, [visit]);
  const reread = useCallback(() => {
    currentVisit.current = undefined;
    advance();
  }, []);

  const isCurrent = useCallback(() => currentVisit.current === visit && !!visit.read && !watch.current, [visit]);
  const isStale = inventory !== undefined && (isLoading || failure !== undefined || isFollowing);

  // Look uses the network. A Refresh finishes with local reads only, until
  // the person opens another page or explicitly asks for this one again.
  const [isLocalOnly, setLocalOnly] = useState(false);
  // Reset before a returning page asks for a local reread in the same commit.
  useLayoutEffect(() => setLocalOnly(false), [id, sourceName, sourceMark]);
  const rereadLocal = useCallback(() => {
    setLocalOnly(true);
    reread();
  }, [reread]);
  const reload = () => {
    if (currentVisit.current !== visit) return;
    setLocalOnly(false);
    reread();
  };

  const refresh = (source: string) => {
    if (!last || currentVisit.current?.read !== last || watch.current?.source === source ||
        !inventory?.sources.some(item => item.name === source && item.isOn)) return;

    watch.current?.request.abort();
    const request = new AbortController();
    watch.current = { source, request };
    setRefreshState({ source, status: { kind: "following" } });
    void follow(appsService.refresh, { source }, {
      signal: request.signal,
      onProgress: progress => {
        if (watch.current?.request !== request || request.signal.aborted || progress.step === "done") return;
        setRefreshState({ source, status: { kind: "following", progress } });
      },
    }).then(result => {
      if (watch.current?.request !== request || request.signal.aborted) return;
      watch.current = undefined;
      // Even a service error can leave a new catalog in place. The last
      // answer must say done, even if fetching already reached 100 percent.
      const status: Refresh["status"] = result.kind !== "done" ? result
        : result.value.step === "done" ? { kind: "done", value: result.value }
        : { kind: "unknown", reason: "unreadable" };
      setRefreshState({ source, status });
      rereadLocal();
    });
  };

  // Withdraw both requests on the first render of a reload. Even when List
  // returns the same builds, the catalog or the person's grants may differ.
  const active = inventory && !isStale ? selection : undefined;
  const listed = active && inventory?.sources.find(item => item.name === sourceName);
  const isPermitted = useSyncExternalStore(shared?.subscribe ?? noSubscription, permitted);
  const pageCurrent = useCallback(() => isCurrent() && permitted(), [isCurrent, permitted]);
  const retired = !isPermitted || (sourceMark !== undefined && (!listed || catalogMarks(listed)?.source !== sourceMark));
  const source = retired ? undefined : listed;
  const installed = active && !retired ? inventory?.apps.find(app => app.id === active.id) : undefined;
  // A job or return visit can retire this reading before the page's
  // Access and Look effects run.
  const details = useCallback<typeof callService>((method, parameters, options) =>
    currentVisit.current?.read && !watch.current && currentVisit.current.permitted() ? call(method, parameters, options) :
      Promise.resolve({ kind: "notSent", reason: "stopped" }), [call]);
  const { offered: report, installed: access } = useAppAccess(active && {
    id: active.id, offer: source?.isOn && !isLocalOnly ? active.offer : undefined, installed,
  }, details);
  // Earlier services can attach another supplier's labels to a valid
  // build. Keep the independent build answer and actual missing reasons.
  const offered = useMemo(() => {
    if (report?.kind !== "done" || (source && catalogMarks(source))) return report;
    const { name, developer, version } = report.value;
    const unknown = { kind: "missing", reason: "not-known" } as const;
    return { ...report, value: { ...report.value,
      name: name.kind === "value" ? unknown : name,
      developer: developer.kind === "value" ? unknown : developer,
      version: version.kind === "value" ? unknown : version,
    } };
  }, [report, source]);
  const page = selection && !restartCheckId && (active || refreshState) ? {
    selection, source, installed, isLookDeferred: !!source?.isOn && isLocalOnly, offered, access, isCurrent: pageCurrent,
  } : undefined;
  return {
    listOrder: order, permitsSource: shared?.permits, inventory, selectedId: id, restartCheckId,
    isLoading, isStale, failure, page, refreshState, isCurrent, refresh, rereadLocal, reload,
  };
});
