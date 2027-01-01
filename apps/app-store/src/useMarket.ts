import { currentLanguage, languageTag } from "@rouge-kit/intl";
import { useLayoutEffect, useRef, useSyncExternalStore } from "react";
import { controller, type DecodedImage } from "@rouge-kit/react";
import { callService, followService, type InstalledApp } from "@rouge-kit/system";
import type { Listing as CatalogRow } from "./listings.ts";
import { readCatalog } from "./readCatalog.ts";
import { updateStatus } from "./updateStatus.ts";
import { useCatalogImport, type MissingReason } from "./useCatalogImport.ts";
import { useStoreActions, type StoreActionsController, type AppRequest } from "./useStoreActions.ts";
import { useStoreIcons, type ReadIcon } from "./useStoreIcons.ts";
import { useStoreIndex } from "./useStoreIndex.ts";
import { useStoreInventory, type StoreInventoryController, type StoreMode } from "./useStoreInventory.ts";
import { storeJobs, useStoreJobs } from "./useStoreJobs.ts";
import { storeRefreshes, useStoreRefresh } from "./useStoreRefresh.ts";
import { useStoreUpdates, type StoreUpdatesController } from "./useStoreUpdates.ts";

export interface Listing {
  readonly id: string;
  readonly name: string;
  readonly publisher?: string;
  readonly summary: string;
  readonly description?: string;
  readonly icon?: DecodedImage;
  readonly row?: CatalogRow;
  readonly flatport?: CatalogRow["flatport"];
  readonly source?: string;
  readonly category: number;
  readonly requests?: readonly string[];
  readonly isSystem?: boolean;
  readonly mustCloseToUpdate?: boolean;
  readonly version?: string;
  readonly size?: number;
  readonly license?: string;
}

export type State = "installed" | "ready" | "new" | "removed" | "blocked";

interface RecentUpdate {
  readonly app: Listing;
  readonly daysAgo?: number;
}

export interface Examples {
  readonly art: typeof import("./storeArt.ts");
  readonly items: readonly Listing[];
  readonly initial: Record<string, State>;
  readonly recent: readonly RecentUpdate[];
  readonly picks: readonly Listing[];
  readonly chart: readonly Listing[];
  readonly categories: readonly {
    readonly picks: readonly Listing[];
    readonly chart: readonly Listing[];
  }[];
  readonly automatic?: { readonly app: string; readonly downloadPercent: number; readonly needsRestart: boolean };
}
export type Stage = "waiting" | "preparing" | "downloading" | "installing" | "removing";
export type Action = "start" | "cancel" | "remove";

interface Job {
  readonly id: string;
  readonly stage: Stage;
  readonly source?: string;
  readonly group?: Examples["automatic"];
  readonly downloadPercent?: number;
}

interface Group {
  readonly isAutomatic: boolean;
  readonly updateNow?: () => void;
  readonly cancel?: () => void;
}

export interface MarketState {
  readonly state: Readonly<Record<string, State>>;
  readonly recent: readonly RecentUpdate[];
  readonly jobs: readonly Job[];
}

export interface MarketController extends MarketState {
  readonly live?: LiveMarket;
  readonly apps: readonly Listing[] | undefined;
  readonly sample: Examples | undefined;
  readonly group?: Group;
  readonly change: (id: string, action: Action) => void;
}

export type Selection = NonNullable<StoreInventoryController["page"]>["selection"];

interface Route {
  readonly selection?: Selection;
  readonly query: string;
  readonly section: string;
  readonly limit: number;
}

export interface LiveMarket {
  readonly store: StoreInventoryController;
  readonly actions: StoreActionsController;
  readonly updates: StoreUpdatesController;
  readonly selected?: Listing;
  readonly total: number;
  readonly isReading: boolean;
  readonly hasMissing: boolean;
  /** Undefined also where the service gives no reason. */
  readonly missingReason: MissingReason | undefined;
  readonly canCheckUpdates: boolean;
  readonly hasActiveUpdate: boolean;
  /** The selected app was removed and the last List says that it is still open. */
  readonly isRemovedButOpen: boolean;
  /** The person's installs that are not in Library yet: at work, or failed until dismissed. */
  readonly installs: readonly {
    readonly app: Listing;
    readonly selection: Selection;
    readonly stage: Stage | undefined;
    readonly percent: number | undefined;
    readonly isFailed: boolean;
    readonly dismiss: () => void;
  }[];
  readonly selectionFor: (app: Listing) => Selection | undefined;
  readonly stateOf: ReturnType<typeof updateStatus>["stateOf"];
}

// Every view uses the same observation and request owner for this process.
export function marketSession(
  mode: StoreMode, call = callService, follow = followService, read = readCatalog, readIcon?: ReadIcon,
) {
  const source = storeJobs(follow);
  return { mode, source, shared: storeRefreshes(source, follow, mode), call, follow, read, readIcon };
}
const session = marketSession("manage");

export const useMarket = controller(function useMarket(route: Route, services = session): MarketController {
  const { mode, call, follow, source, shared, read, readIcon } = services;
  const architecture = process.arch === "arm64" ? "aarch64" : "x86_64";
  const locale = languageTag(currentLanguage());
  const local = route.section === "library" || route.section === "updates";
  // A page needs the sources' offers wherever it was opened: a removed app is installed from it.
  const store = useStoreInventory(mode, route.selection, call, follow, shared,
    local && !route.selection ? undefined : { architecture, locale });
  const actions = useStoreActions(store, source, call);
  const catalog = useStoreRefresh(store, actions.catalogs, shared);
  const updates = useStoreUpdates(store, source, call);
  const { snapshot } = useStoreJobs(source);
  const { jobs, recent, group, stateOf } = updateStatus(store, snapshot);
  const { isReading, hasMissing, missingReason } = useCatalogImport(catalog, actions.catalogs, architecture, locale, read);
  const index = useStoreIndex(catalog, actions.catalogs, architecture, locale, route.query, 0, route.limit, {
    distinctApps: true, sources: store.inventory?.sources,
  });
  const inventory = !store.isStale ? store.inventory : undefined;
  const installed = new Map(inventory?.apps.map(app => [app.id, app]));
  const sources = new Map(inventory?.sources.map(item => [item.name, item.title]));
  function copy(app: InstalledApp): Listing {
    return {
      id: app.id, source: app.source, publisher: sources.get(app.source) || app.source,
      name: app.name.kind === "value" ? app.name.value : app.id,
      version: app.version.kind === "value" ? app.version.value : undefined,
      isSystem: app.place === "image", summary: "", category: -1,
    };
  }
  const updating = new Set(jobs.flatMap(job =>
    job.kind === "update" && installed.get(job.id)?.source === job.source ? [job.id] : []));
  const { page } = store;
  const asked: readonly AppRequest[] =
    useSyncExternalStore(source.requests.subscribe, source.requests.all);
  const installs = asked.flatMap(request => {
    const { id } = request.build;
    const isFailed = !!request.failed || request.reply.kind === "failed" || request.reply.kind === "notSent";
    if (request.kind !== "install" || !request.selection || installed.has(id) || !(isFailed || request.isPending)) return [];
    const job = isFailed ? undefined : jobs.find(job => job.id === id && job.source === request.build.source);
    return [{
      app: { id, source: request.build.source, name: request.name ?? id, summary: "", category: -1 },
      selection: request.selection, isFailed,
      stage: isFailed ? undefined : job?.stage ?? "waiting" as const, percent: job?.downloadPercent,
      dismiss: () => source.requests.forget(id),
    }];
  });
  const offer = page?.offered?.kind === "done" ? page.offered.value : undefined;
  const choice = route.selection;
  const supplier = page?.source?.name;
  // The read-only service can list an app before it can answer Look. Show
  // the selected catalog label until a real offer identifies its own branch.
  const description = offer ? index.pageCatalog?.offeredFor(catalog)
    : page?.choices?.available.find(row => row.origin === page.source) ??
      index.matches.find(row => row.id === choice?.id && row.origin === page?.source);
  const isReadOnly = !store.canManage || page?.isLookDeferred;
  // A List that is read again, and the catalog's import after it, would empty the page for a
  // moment and lose the person's place. The last rows stay meanwhile, unless a source is
  // another one. A press on them does nothing, as selectionFor answers from the new reading.
  const view = JSON.stringify([route.section, route.query, route.limit]);
  const marks = JSON.stringify(store.inventory?.sources.map(item =>
    [item.name, item.isOn, item.mark.kind === "value" && item.mark.value]));
  const isRereading = !choice && !!store.inventory && !store.failure &&
    (store.isStale || actions.catalogs.isStale || isReading);
  const held = useRef<{
    view: string; marks: string; items: Listing[]; total: number;
    hasMissing: boolean; missingReason: MissingReason | undefined;
  }>(undefined);
  const last = held.current;
  const shown = isRereading && last?.view === view && last.marks === marks ? last : undefined;
  const icons = useStoreIcons(catalog, !local && !choice ? index.matches : [],
    !local ? index.pageCatalog : undefined, readIcon, !local && isReadOnly ? description : undefined, !!shown);
  const items: Listing[] = local ? [...installed.values()].filter(app =>
    route.section === "library" || updating.has(app.id) || stateOf(app.id, app.source) === "new").map(copy)
    : index.matches.map(row => {
      const pixels = icons.results.get(row);
      return {
        id: row.id, name: row.name || row.id, summary: row.summary ?? "", category: -1,
        icon: pixels, publisher: row.origin.title || row.source, source: row.source, row,
      };
    });

  // A removed app has left List, and a page from Library has no catalog row.
  const had = useRef<Pick<Listing, "id" | "name">>(undefined);
  useLayoutEffect(() => {
    if (page?.installed) had.current = copy(page.installed);
  });
  const selected: Listing | undefined = !choice ? undefined
    : page?.installed ? copy(page.installed) : {
      id: choice.id, source: supplier, category: -1, summary: description?.summary ?? "",
      icon: icons.page,
      // Only Look identifies the offered branch. The search result can be
      // a different branch even when both belong to the same source.
      flatport: offer ? description?.flatport : undefined,
      name: offer?.name.kind === "value" ? offer.name.value : description?.name ||
        (!choice.offer && page?.choices?.available[0]?.name) ||
        (had.current?.id === choice.id ? had.current.name : choice.id),
      version: offer?.version.kind === "value" ? offer.version.value : undefined,
      publisher: page?.source?.title || supplier,
    };
  function selectionFor(app: Listing) {
    if (app.row) return index.openFor(app.row);
    if (store.isCurrent() && installed.get(app.id)?.source === app.source) return { id: app.id };
  }
  function change(id: string, action: Action) {
    if (id !== page?.selection.id) return;
    if (action === "remove") actions.remove?.();
    else if (action === "cancel") actions.cancel?.();
    else (actions.install ?? actions.update)?.();
  }
  const now = { view, marks, items, total: local ? items.length : index.total, hasMissing, missingReason };
  useLayoutEffect(() => {
    if (!isRereading) held.current = inventory && !choice ? now : undefined;
  });
  return {
    apps: shown?.items ?? (inventory ? items : undefined), sample: undefined, state: {}, jobs,
    recent: recent.flatMap(item => {
      const app = installed.get(item.id);
      return app && app.source === item.source ? [{ app: copy(app) }] : [];
    }),
    group: group && { isAutomatic: group.isAutomatic, updateNow: updates.updateNow, cancel: updates.cancel },
    live: {
      store: catalog, actions, updates, selected, selectionFor, stateOf,
      total: (shown ?? now).total, isReading, hasMissing: (shown ?? now).hasMissing,
      missingReason: (shown ?? now).missingReason,
      hasActiveUpdate: updating.size > 0, installs,
      // A reread keeps the last answer, so that the line does not come and go.
      isRemovedButOpen: !store.failure && store.inventory?.kept.kind === "value" &&
        store.inventory.kept.value.some(app => app.id === choice?.id && app.isRunning === true),
      canCheckUpdates: snapshot.kind === "value" && inventory?.imageApps === "known" &&
        !actions.catalogs.isStale && inventory.apps.every(app => app.place === "image" ||
          (app.hasUpdate.kind === "value" && (!app.hasUpdate.value || stateOf(app.id, app.source) === "new"))),
    },
    change,
  };
});
