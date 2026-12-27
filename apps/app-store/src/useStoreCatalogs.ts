import { useCallback, useLayoutEffect, useMemo, useRef, useState } from "react";
import { controller } from "@rouge-kit/react";
import type { AppSource } from "@rouge-kit/system";
import { catalogMarks, catalogSelection, catalogSearch, prepareListings, type CatalogEntry, type Listing, type prepareSearch } from "./listings.ts";
import type { StoreActionsController } from "./useStoreActions.ts";
import type { StoreInventoryController } from "./useStoreInventory.ts";

type Catalog = ReturnType<typeof prepareListings>;
type Search = ReturnType<typeof prepareSearch>;
type Source = { readonly source: AppSource } & (
  | { readonly kind: "loading" | "missing" | "failed" }
  | { readonly kind: "ready"; readonly catalog: Catalog }
);

/** Return undefined for a missing catalog. The reader owns its files. Keep
 * icons tied to this read's directory until abort and outstanding reads drain. */
type ReadCatalog = (
  source: AppSource, architecture: string, signal: AbortSignal, locale?: string,
) => Promise<readonly CatalogEntry[] | undefined>;

export interface StoreCatalogsController {
  /** Enabled sources in inventory order, including ones without local data. */
  readonly sources: readonly Source[];
  readonly search: Search | undefined;
  readonly matches: readonly Listing[];
  /** Pass to useStoreIcons. The service's offer determines the exact branch. */
  readonly pageCatalog: Catalog | undefined;
  /** Pass the pressed listing itself. Look supplies the branch and commit. */
  readonly selectionFor: (row: Listing) => NonNullable<StoreInventoryController["page"]>["selection"] | undefined;
}

export const useStoreCatalogs = controller(function useStoreCatalogs(
  store: StoreInventoryController, observation: StoreActionsController["catalogs"],
  architecture: string, read: ReadCatalog, locale?: string, query = "",
): StoreCatalogsController {
  const inventory = store.isStale || observation.isStale ? undefined : store.inventory;
  // This array identifies a single read even on the first render after
  // replacement. Selection and queries are independent of its lifetime.
  const initial = useMemo(() => inventory?.sources.filter(source => source.isOn).map<Source>(source => ({
    source, kind: catalogMarks(source) ? "loading" : "missing",
  })) ?? [], [inventory, architecture, read, locale]);
  const [last, setLast] = useState<{ initial: readonly Source[]; sources: readonly Source[]; search?: Search }>();
  const queue = useRef<{ active: number; fill?: () => void }>({ active: 0 });

  useLayoutEffect(() => {
    setLast(undefined);
    const work = queue.current;
    const request = new AbortController();
    const sources = initial.slice();
    const add = catalogSearch(store, locale);
    let next = 0;
    let search: Search | undefined;

    async function load(index: number) {
      const { source } = sources[index];
      try {
        const entries = await read(source, architecture, request.signal, locale);
        if (request.signal.aborted) return;
        if (entries !== undefined) {
          const catalog = prepareListings(source, architecture, entries);
          search = add(catalog);
          sources[index] = { source, kind: "ready", catalog };
        } else {
          sources[index] = { source, kind: "missing" };
        }
      } catch {
        if (request.signal.aborted) return;
        sources[index] = { source, kind: "failed" };
      }
      setLast({ initial, sources: sources.slice(), search });
    }

    // A retired read still occupies its slot. On settlement take the next
    // source from the current inventory, never from an abandoned queue.
    function fill() {
      while (!request.signal.aborted && work.active < 2 && next < sources.length) {
        const index = next++;
        if (sources[index].kind !== "loading") continue;
        work.active++;
        void load(index).finally(() => {
          work.active--;
          work.fill?.();
        });
      }
    }
    work.fill = fill;
    queueMicrotask(fill);
    return () => {
      work.fill = undefined;
      request.abort();
    };
  }, [initial]);

  const current = last?.initial === initial ? last : undefined;
  const sources = current?.sources ?? initial;
  const selected = sources.find(item => item.source === store.page?.source);
  const search = current?.search;
  // A search belongs to one fresh inventory. Page and offer updates can reuse its matches.
  const matches = useMemo(() => search?.matchesFor(store, query) ?? [], [search, query]);

  // A late source may move a listing without replacing it. Retire a press
  // when the query or read changes, even if the person later types the same text.
  const visit = useMemo(() => ({ initial, query }), [initial, query]);
  const shown = useRef<{ visit: typeof visit; matches: readonly Listing[] } | undefined>(undefined);
  useLayoutEffect(() => {
    shown.current = { visit, matches };
    return () => { shown.current = undefined; };
  }, [visit, matches]);

  const { isCurrent } = store;
  const selectionFor = useCallback((row: Listing) => {
    const latest = shown.current;
    if (latest?.visit !== visit || !isCurrent() || !observation.isCurrent() || !latest.matches.includes(row)) return undefined;
    return catalogSelection(row);
  }, [visit, isCurrent, observation]);

  return { sources, search, matches, pageCatalog: selected?.kind === "ready" ? selected.catalog : undefined, selectionFor };
});
