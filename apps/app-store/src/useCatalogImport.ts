import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { getDb } from "@rouge-kit/live-query";
import { controller } from "@rouge-kit/react";
import { CatalogChanged, readCatalog } from "./readCatalog.ts";
import { catalogEditions, catalogKey, publishCatalog } from "./useStoreIndex.ts";
import type { StoreInventoryController } from "./useStoreInventory.ts";
import type { StoreActionsController } from "./useStoreActions.ts";

// The service permits one Text call at a time. A replacement waits for
// the previous reader to finish closing, then checks the shared cache.
let previous = Promise.resolve();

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
    const { rereadLocal } = store;
    async function load(sources: NonNullable<typeof inventory>["sources"]) {
      let hasMissing = false;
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
          // A changed answer invalidates every part. Recheck once. Repeated
          // disagreement must not cause a List / Text loop.
          if (error instanceof CatalogChanged && !changed.current.has(source.name)) {
            changed.current.add(source.name);
            rereadLocal();
            return;
          }
          hasMissing = true;
        }
      }
      if (!signal.aborted && check.current()) setResult({ inventory, hasMissing });
    }
    previous = previous.then(() => load(inventory.sources));
    return () => request.abort();
  }, [inventory, architecture, locale, read]);
  return {
    isReading: !!inventory && result?.inventory !== inventory,
    hasMissing: !!inventory && result?.inventory === inventory && result.hasMissing,
  };
});
