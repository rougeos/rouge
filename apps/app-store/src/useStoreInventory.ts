import { useCallback, useEffect, useLayoutEffect, useMemo, useReducer, useRef, useState, useSyncExternalStore } from "react";
import { controller } from "@rouge-kit/react";
import {
  appsService, appsServiceError, callService, followService, type AppSource, type CatalogueRefresh, type InstalledApp, type InstalledApps, type ServiceResult,
} from "@rouge-kit/system";
import type { storeRefreshes } from "./useStoreRefresh.ts";
import { catalogMarks, catalogSelection, type Listing } from "./listings.ts";
import { catalogRetry, wasInterrupted } from "./readCatalog.ts";
import { offeredBranch, sourceOffers, type CatalogView } from "./useStoreIndex.ts";
import { useAppAccess, type AccessSelection, type AppAccessController } from "./useAppAccess.ts";

export type StoreMode = "browse" | "manage";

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
  readonly canManage: boolean;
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
    /** Present in the indexed Store. Missing evidence holds the choice
     *  pending. A withdrawn supplier or offer requires a new choice. */
    readonly choices?: {
      readonly status: "installed" | "selected" | "pending" | "lost" | "choose";
      readonly available: readonly Listing[];
      readonly unavailable: readonly AppSource[];
      readonly choose: (row: Listing) => Selection | undefined;
    };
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
  /** Recheck local state that changed behind the page. A Look that the page
   *  asked for stays, pending or answered, while it still fits (T851). */
  readonly recheckLocal: () => void;
  /** Reads again and asks the page's source anew, for what the person did on this page. */
  readonly lookAgain: () => void;
  /** Explicitly reread the page, including the network Look if a source is selected. */
  readonly reload: () => void;
}

const noSubscription = () => () => {};
const noSnapshot = () => undefined;
let nextList = 0;

// A queued read must sample after the event that requested it. Canceling
// a page removes it from the queue. Kit closes an active socket on abort.
export function readQueue(limit: number) {
  const waiting = new Set<() => void>();
  let active = 0;
  return (signal: AbortSignal, read: () => Promise<void>) => {
    function release() {
      active--;
      waiting.values().next().value?.();
    }
    function stop() {
      // Let Kit handle the abort and any other pages retire first.
      if (!waiting.delete(start)) {
        queueMicrotask(release);
      }
    }
    function start() {
      waiting.delete(start);
      active++;
      void read().finally(() => {
        signal.removeEventListener("abort", stop);
        if (!signal.aborted) {
          release();
        }
      });
    }
    signal.addEventListener("abort", stop, { once: true });
    if (active < limit) {
      start();
    } else {
      waiting.add(start);
    }
  };
}

// Eight calls in all, including two Watches, a Text and two pictures.
const list = readQueue(2);

// A List already in flight when a job ended cannot verify its result.
export function lastListStarted() {
  return nextList;
}

/** The offer that the page's Look is about, and what has to stay for its answer to fit. */
interface Looked {
  readonly id: string;
  readonly source: string;
  readonly commit?: string;
  readonly selectedMark?: string;
  readonly mark?: string;
  readonly catalog?: string;
  readonly copy?: string;
}

function isSameOffer(a: Looked, b: Pick<Looked, "id" | "source" | "commit" | "selectedMark">) {
  return a.id === b.id && a.source === b.source && a.commit === b.commit && a.selectedMark === b.selectedMark;
}

interface Read {
  readonly listOrder: number;
  readonly revision: number;
  readonly call: typeof callService;
  readonly inventory: InstalledApps | undefined;
  readonly failure: Failure | undefined;
}

export const useStoreInventory = controller(function useStoreInventory(
  mode: StoreMode,
  selection: Selection | undefined,
  call: typeof callService = callService,
  follow: typeof followService = followService,
  shared?: ReturnType<typeof storeRefreshes>,
  view?: CatalogView,
): StoreInventoryController {
  const canManage = mode === "manage";
  // A local recheck or an interrupted List must not repeat an online Look.
  const [isLocalOnly, setLocalOnly] = useState(false);
  const [revision, advance] = useReducer((n: number) => n + 1, 0);
  const [last, setLast] = useState<Read>();
  /** The Look that the last commit was about, and the last one that was sent. */
  const wanted = useRef<Looked | undefined>(undefined);
  const looked = useRef<Looked | undefined>(undefined);
  const isAsked = useCallback(() => !!wanted.current && !!looked.current && isSameOffer(looked.current, wanted.current), []);
  useEffect(() => {
    const reading = new AbortController();
    const retry = catalogRetry(reading.signal);
    const start = () => list(reading.signal, read);
    async function read() {
      const listOrder = ++nextList;
      const result = await call(appsService.list, {}, { signal: reading.signal });
      if (reading.signal.aborted) return;
      if (result.kind === "done") {
        setLast({ listOrder, revision, call, inventory: result.value, failure: undefined });
      } else {
        setLast(previous => ({
          listOrder, revision, call, inventory: previous?.call === call ? previous.inventory : undefined, failure: result,
        }));
        // Standalone job checks already reconcile through Watch.
        if ((!canManage || shared) && wasInterrupted(result) && retry(start) && !isAsked()) {
          setLocalOnly(true);
        }
      }
    }
    start();
    return () => reading.abort();
  }, [call, revision, canManage, shared]);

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

  // Reset before a returning page asks for a local reread in the same commit.
  useLayoutEffect(() => setLocalOnly(false), [id, sourceName, sourceMark]);
  const rereadLocal = useCallback(() => {
    looked.current = undefined;
    setLocalOnly(true);
    reread();
  }, [reread]);
  const recheckLocal = useCallback(() => {
    // Without a Look to keep, what comes next stays on this machine.
    if (!isAsked()) setLocalOnly(true);
    reread();
  }, [isAsked, reread]);
  const lookAgain = useCallback(() => {
    looked.current = undefined;
    setLocalOnly(false);
    reread();
  }, [reread]);
  const reload = () => {
    if (currentVisit.current === visit) lookAgain();
  };

  const refresh = (source: string) => {
    if (!canManage || !last || currentVisit.current?.read !== last || watch.current?.source === source ||
        !inventory?.sources.some(item => item.name === source && item.isOn)) return;

    watch.current?.request.abort();
    looked.current = undefined;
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
  const retired = !isPermitted || (sourceMark !== undefined && (!listed || catalogMarks(listed)?.source !== sourceMark));
  const installed = active && (view || !retired) ? inventory?.apps.find(app => app.id === active.id) : undefined;
  const observed = useSyncExternalStore(view && shared ? shared.subscribe : noSubscription,
    view && shared ? shared.observed : noSnapshot);
  const appId = active?.id;
  const offers = useMemo(() => {
    if (!view || !inventory || !appId) return undefined;
    const sources = inventory.sources;
    const visible = shared ? sources.filter(item => shared.accepts(order, item)) : sources;
    return sourceOffers(sources, visible, appId, view);
  }, [view?.architecture, view?.locale, inventory, appId, shared, order, observed]);
  const copies = useSyncExternalStore(offers?.subscribe ?? noSubscription, offers?.current ?? noSnapshot);
  const options = useMemo(() => offers && copies && offers.resolve(copies), [offers, copies]);
  const selected = options?.available.find(row => row.origin === listed);
  const source = retired || (view && (installed || !selected || !sourceMark)) ? undefined : listed;
  // A job or return visit can retire this reading before either effect.
  // Only Look depends on the selected supplier. Access follows the installed
  // copy even when that supplier disappeared from the new List.
  const details = useCallback<typeof callService>((method, parameters, options) => {
    if (!currentVisit.current?.read || watch.current ||
        (method !== appsService.access && !currentVisit.current.permitted())) {
      return Promise.resolve({ kind: "notSent", reason: "stopped" });
    }
    if (method === appsService.look) looked.current = wanted.current;
    return call(method, parameters, options);
  }, [call]);
  // A reread hides the page's source for a while. The Look asked for it goes
  // on, and only another answer from List can take it away.
  const held = wanted.current;
  const kept = held && selection?.offer && isSameOffer(held,
    { id: selection.id, source: selection.offer.source, commit: selection.offer.commit, selectedMark: sourceMark })
    ? held : undefined;
  const mark = listed?.mark.kind === "value" ? listed.mark.value : undefined;
  const copy = installed && `${installed.source} ${installed.commit}`;
  const catalog = listed && catalogMarks(listed)?.catalog;
  const look: Looked | undefined = isLocalOnly || !selection?.offer ? undefined
    : !active ? kept && looked.current && isSameOffer(looked.current, kept) && looked.current.catalog === kept.catalog
      ? kept : undefined
    : listed?.isOn && !retired && (source || (kept && kept.mark === mark && kept.copy === copy))
      ? { id: selection.id, source: listed.name, commit: selection.offer.commit, selectedMark: sourceMark,
        mark, catalog, copy }
      : undefined;
  useLayoutEffect(() => { wanted.current = look; });
  const asked = active?.id ?? look?.id;
  const { offered: report, installed: access } = useAppAccess(canManage && asked ? {
    id: asked, installed,
    offer: look && { source: look.source, commit: look.commit, edition: look.catalog },
  } : undefined, details);
  // Look may have selected another branch. Require its exact bundle,
  // independently of the preferred branch that matched the search.
  const branchName = report?.kind === "done" ? report.value.branch : undefined;
  const branch = useMemo(() => view && source && appId && branchName !== undefined
    ? offeredBranch(source, appId, branchName, view) : undefined,
  [view?.architecture, view?.locale, source, appId, branchName]);
  const exact = useSyncExternalStore(branch?.subscribe ?? noSubscription, branch?.current ?? noSnapshot);
  const pageCurrent = useCallback(() => isCurrent() && permitted() &&
    offers?.current() === copies && branch?.current() === exact &&
    (!source || !view || !shared || shared.accepts(order, source)),
  [isCurrent, permitted, offers, copies, branch, exact, source, !!view, shared, order]);
  const missing = report?.kind === "done" && report.value.version.kind === "missing"
    ? report.value.version.reason : undefined;
  const isAbsent = !!view && ((!!exact && !exact.length) || missing === "not-listed" || missing === "no-catalogue");
  // Earlier services can attach another supplier's labels to a valid
  // build. Keep the independent build answer and actual missing reasons.
  const offered = useMemo<AppAccessController["offered"]>(() => {
    if (isAbsent) return { kind: "changed" };
    if (report?.kind !== "done" || (source && catalogMarks(source))) return report;
    const { name, developer, version } = report.value;
    const unknown = { kind: "missing", reason: "not-known" } as const;
    return { ...report, value: { ...report.value,
      name: name.kind === "value" ? unknown : name,
      developer: developer.kind === "value" ? unknown : developer,
      version: version.kind === "value" ? unknown : version,
    } };
  }, [report, source, isAbsent]);
  const error = report?.kind === "failed" && appsServiceError(report.error);
  // Older images let Software browse, but deny both permission reports
  // and changes. Keep the listing and retire actions for this page.
  const isReadOnly = error === "NotAllowed" ||
    (access?.kind === "failed" && appsServiceError(access.error) === "NotAllowed");
  const lost = isAbsent || report?.kind === "changed" || error === "UnknownSource" || error === "SourceOff" ||
    error === "UnknownApp" || !listed?.isOn || (listed.mark.kind === "value" && listed.mark.value !== sourceMark) ||
    (!selected && !options?.unavailable.includes(listed));
  const status = installed ? "installed" : sourceName !== undefined
    ? lost ? "lost" : source ? "selected" : "pending"
    : !options?.first && options?.unavailable.length ? "pending" : "choose";
  const available = status === "lost" && source ? options?.available.filter(row => row !== selected) : options?.available;
  const choices: NonNullable<StoreInventoryController["page"]>["choices"] = options && available && {
    status,
    available,
    unavailable: options.unavailable,
    choose: row => {
      if (!isCurrent() || installed || !available.includes(row) || offers?.current() !== copies ||
          branch?.current() !== exact) return undefined;
      const next = catalogSelection(row);
      if (shared && (!next || !shared.accepts(order, row.origin) || !shared.permits(order, row.source, next.sourceMark))) {
        return undefined;
      }
      return next;
    },
  };
  const page = selection && !restartCheckId && (active || refreshState) ? {
    selection: choices && installed ? { id: installed.id } : selection,
    choices, source: choices?.status === "lost" ? undefined : source,
    installed, isLookDeferred: !!source?.isOn && isLocalOnly, offered, access, isCurrent: pageCurrent,
  } : undefined;
  return {
    canManage: canManage && !isReadOnly, listOrder: order, permitsSource: shared?.permits, inventory, selectedId: id, restartCheckId,
    isLoading, isStale, failure, page, refreshState, isCurrent, refresh, rereadLocal, recheckLocal, lookAgain, reload,
  };
});
