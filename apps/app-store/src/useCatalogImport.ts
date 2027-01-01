import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { getDb } from "@rouge-kit/live-query";
import { controller } from "@rouge-kit/react";
import type { AppSource } from "@rouge-kit/system";
import { CatalogChanged, CatalogInterrupted, catalogRetry, readCatalog } from "./readCatalog.ts";
import { catalogEditions, catalogKey, publishCatalog } from "./useStoreIndex.ts";
import type { StoreInventoryController } from "./useStoreInventory.ts";
import type { StoreActionsController } from "./useStoreActions.ts";

// The service permits one Text call at a time. A replacement waits for
// the previous reader to finish closing, then checks the shared cache.
let previous = Promise.resolve();

// Why a source has no list yet, the reason a person can act on first.
const REASONS = ["offline", "metered", "failed", "fetching"] as const;
export type MissingReason = (typeof REASONS)[number];

// Reads follow the inventory, never the search text or page. Changing supplier
// or losing Watch withdraws the old results even before the helper exits.
export const useCatalogImport = controller(function useCatalogImport(
  store: StoreInventoryController, observation: StoreActionsController["catalogs"],
  architecture: string, locale: string, read = readCatalog,
) {
  const inventory = store.isStale || observation.isStale ? undefined : store.inventory;
  const [result, setResult] = useState<{ inventory: typeof inventory; hasMissing: boolean }>();
  const changed = useRef(new Set<string>());
  const check = useRef<() => boolean>(() => false);
  useLayoutEffect(() => {
    check.current = () => store.isCurrent() && observation.isCurrent();
    return () => { check.current = () => false; };
  });
  useEffect(() => {
    if (!inventory) return;
    const db = getDb();
    const request = new AbortController();
    const { signal } = request;
    const { recheckLocal } = store;
    const retry = catalogRetry(signal);
    let hasMissing = false;
    function enqueue(sources: readonly AppSource[]) {
      previous = previous.then(() => load(sources));
    }
    async function load(sources: readonly AppSource[]) {
      const interrupted: AppSource[] = [];
      for (const source of sources) {
        if (signal.aborted || !check.current()) return;
        if (!source.isOn) continue;
        const key = catalogKey(source, architecture, locale);
        if (!key || sources.some(other => other !== source && other.name === source.name)) {
          hasMissing = true;
          continue;
        }
        try {
          const editions = catalogEditions(db, source);
          if (editions.includes(key)) continue;
          const entries = await read(source, architecture, signal, locale);
          if (signal.aborted || !check.current()) return;
          if (entries) {
            publishCatalog(db, source, architecture, locale, entries, editions);
            changed.current.delete(source.name);
          } else hasMissing = true;
        } catch (error) {
          if (signal.aborted || !check.current()) return;
          if (error instanceof CatalogInterrupted) {
            interrupted.push(source);
            continue;
          }
          // A changed answer invalidates every part. Recheck once. Repeated
          // disagreement must not cause a List / Text loop.
          if (error instanceof CatalogChanged && !changed.current.has(source.name)) {
            changed.current.add(source.name);
            recheckLocal();
            return;
          }
          hasMissing = true;
        }
      }
      if (signal.aborted || !check.current()) return;
      // Keep the same marks, and repeat only the interrupted transfers.
      // Another window can finish importing them while this one waits.
      if (interrupted.length && retry(() => enqueue(interrupted))) {
        return;
      }
      setResult({ inventory, hasMissing: hasMissing || interrupted.length > 0 });
    }
    enqueue(inventory.sources);
    return () => request.abort();
  }, [inventory, architecture, locale, read]);
  // The last answer also while List is read again, so that the words do not change for it.
  const missing = store.inventory?.sources.filter(source => source.isOn && source.catalogue.kind === "missing");
  return {
    missingReason: REASONS.find(reason => missing?.some(source => source.catalogueFetch === reason)),
    isReading: !!inventory && result?.inventory !== inventory,
    hasMissing: !!inventory && result?.inventory === inventory && result.hasMissing,
  };
});
