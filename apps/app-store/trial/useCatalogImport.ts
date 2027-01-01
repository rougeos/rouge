// T3101, a trial that never lands: useCatalogImport written with Effect. A measuring job copies it
// over src/useCatalogImport.ts; its interface and behaviour are meant to be the same.
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import * as Effect from "effect/Effect";
import * as Semaphore from "effect/Semaphore";
import { getDb } from "@rouge-kit/live-query";
import { controller } from "@rouge-kit/react";
import type { AppSource } from "@rouge-kit/system";
import { CatalogChanged, CatalogInterrupted, readCatalog } from "./readCatalog.ts";
import { catalogEditions, catalogKey, publishCatalog } from "./useStoreIndex.ts";
import type { StoreInventoryController } from "./useStoreInventory.ts";
import type { StoreActionsController } from "./useStoreActions.ts";

// The service permits one Text call at a time.
const reading = Semaphore.makeUnsafe(1);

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
    const { recheckLocal } = store;
    let hasMissing = false;

    // An interrupted Effect aborts the signal and moves on. This one also waits for the reader
    // to have closed, so that the next one does not start beside it.
    const readOne = (source: AppSource) => Effect.callback<Awaited<ReturnType<typeof read>>, unknown>((resume, signal) => {
      const pending = read(source, architecture, signal, locale);
      pending.then(value => resume(Effect.succeed(value)), error => resume(Effect.fail(error)));
      return Effect.promise(() => pending.then(() => {}, () => {}));
    });

    // The sources to read again, or nothing where the whole page is read again.
    const load = (sources: readonly AppSource[]) => Effect.gen(function* () {
      const interrupted: AppSource[] = [];
      for (const source of sources) {
        if (!check.current()) return undefined;
        if (!source.isOn) continue;
        const key = catalogKey(source, architecture, locale);
        if (!key || sources.some(other => other !== source && other.name === source.name)) {
          hasMissing = true;
          continue;
        }
        const isOver = yield* Effect.gen(function* () {
          const editions = yield* Effect.try({ try: () => catalogEditions(db, source), catch: error => error });
          if (editions.includes(key)) return false;
          const entries = yield* readOne(source);
          if (!check.current()) return true;
          if (entries) {
            yield* Effect.try({ try: () => publishCatalog(db, source, architecture, locale, entries, editions), catch: error => error });
            changed.current.delete(source.name);
          } else hasMissing = true;
          return false;
        }).pipe(Effect.catch(error => Effect.sync(() => {
          if (!check.current()) return true;
          if (error instanceof CatalogInterrupted) {
            interrupted.push(source);
          } else if (error instanceof CatalogChanged && !changed.current.has(source.name)) {
            // A changed answer invalidates every part. Recheck once. Repeated
            // disagreement must not cause a List / Text loop.
            changed.current.add(source.name);
            recheckLocal();
            return true;
          } else hasMissing = true;
          return false;
        })));
        if (isOver) return undefined;
      }
      return check.current() ? interrupted : undefined;
    });

    const fiber = Effect.runFork(Effect.gen(function* () {
      let pending = inventory.sources;
      // The reader is free between attempts, at 1, 3 and 7 seconds.
      for (let delay = 1_000; ; delay *= 2) {
        const interrupted = yield* reading.withPermit(load(pending));
        if (!interrupted) return;
        if (!interrupted.length || delay > 4_000) {
          setResult({ inventory, hasMissing: hasMissing || interrupted.length > 0 });
          return;
        }
        yield* Effect.sleep(delay);
        pending = interrupted;
      }
    }));
    return () => { fiber.interruptUnsafe(); };
  }, [inventory, architecture, locale, read]);
  // The last answer also while List is read again, so that the words do not change for it.
  const missing = store.inventory?.sources.filter(source => source.isOn && source.catalogue.kind === "missing");
  return {
    missingReason: REASONS.find(reason => missing?.some(source => source.catalogueFetch === reason)),
    isReading: !!inventory && result?.inventory !== inventory,
    hasMissing: !!inventory && result?.inventory === inventory && result.hasMissing,
  };
});
