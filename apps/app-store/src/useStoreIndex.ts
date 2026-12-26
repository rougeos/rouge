import { useCallback, useLayoutEffect, useMemo, useRef } from "react";
import { getDb, useLiveQuery, type LiveDb } from "@rouge-kit/live-query";
import { controller } from "@rouge-kit/react";
import type { AppSource } from "@rouge-kit/system";
import { listedOffer, searchTerms, type Listing } from "./listings.ts";
import type { StoreActionsController } from "./useStoreActions.ts";
import type { StoreCatalogsController } from "./useStoreCatalogs.ts";
import type { StoreInventoryController } from "./useStoreInventory.ts";

// A publication replaces one complete catalog in one transaction. Keep
// nonpreferred builds too, for the exact branch identified by Look.
// Payload is the resolved Listing without origin. Never save a List path.
export function createStoreIndex(db: LiveDb) {
  db.raw.exec(`
    CREATE TABLE IF NOT EXISTS store_listings(
      catalog TEXT NOT NULL, bundle TEXT NOT NULL, payload TEXT NOT NULL,
      ordinal INTEGER NOT NULL, chosen INTEGER NOT NULL, label TEXT NOT NULL, words TEXT NOT NULL,
      PRIMARY KEY(catalog, bundle));
    CREATE INDEX IF NOT EXISTS store_search ON store_listings(catalog, ordinal) WHERE chosen = 1;
  `);
}

export function catalogKey(source: AppSource, architecture: string, locale: string) {
  if (!source.isOn || source.mark.kind !== "value" || source.catalogue.kind !== "value" ||
      source.catalogue.value.mark.kind !== "value") return undefined;
  return JSON.stringify([source.name, source.mark.value, source.catalogue.value.mark.value,
    source.branch.kind === "value" ? source.branch.value : "", architecture, locale]);
}

export interface StoreIndexController extends Pick<StoreCatalogsController, "matches" | "selectionFor"> {
  readonly total: number;
  readonly pageCatalog: Pick<NonNullable<StoreCatalogsController["pageCatalog"]>, "offeredFor"> | undefined;
}

// Join just the enabled current catalogs *before* ranking, counting or
// limiting. Count and page share one SQLite snapshot even past the end.
const search = `
  WITH hits AS MATERIALIZED (
    SELECT l.rowid AS ref, c.key AS origin, ordinal, instr(label, ?) = 1 AS prefix
    FROM json_each(?) c JOIN store_listings l ON l.catalog = c.value
    WHERE chosen = 1 AND NOT EXISTS (SELECT 1 FROM json_each(?) t WHERE instr(l.words, t.value) = 0)
  ), page AS (
    SELECT * FROM hits ORDER BY prefix DESC, origin, ordinal LIMIT 24 OFFSET ?
  )
  SELECT total, origin, payload FROM (SELECT count(*) AS total FROM hits)
  LEFT JOIN page ON true LEFT JOIN store_listings ON rowid = ref
  ORDER BY prefix DESC, origin, page.ordinal`;
const exact = "SELECT payload FROM store_listings WHERE catalog = ? AND bundle = ?";
const tables = ["store_listings"];

function listing(payload: string, origin: AppSource): Listing {
  return { ...JSON.parse(payload), origin };
}

/** Use the current local inventory. Its owner retires it synchronously
 * before a reread, including after a Watch change or reconnection. */
export const useStoreIndex = controller(function useStoreIndex(
  store: StoreInventoryController, observation: StoreActionsController["catalogs"],
  architecture: string, locale: string, query: string, offset = 0,
): StoreIndexController {
  const inventory = store.isStale || observation.isStale ? undefined : store.inventory;
  const catalogs = useMemo(() => {
    const sources = inventory?.sources ?? [];
    return sources.flatMap(source => {
      const key = catalogKey(source, architecture, locale);
      return key && !sources.some(other => other !== source && other.name === source.name) ? [{ key, source }] : [];
    });
  }, [inventory, architecture, locale]);

  const { needle, terms } = searchTerms(query, locale);
  const params = [needle, JSON.stringify(catalogs.map(item => item.key)), JSON.stringify(terms), offset];
  const rows = useLiveQuery<{ total: number; origin: number; payload: string | null }>(search, params, tables);
  const matches = useMemo(() => rows.flatMap(row =>
    row.payload ? [listing(row.payload, catalogs[row.origin].source)] : []), [rows, catalogs, query, offset]);

  // A press can precede the render of either a new List or a new publication.
  const db = getDb();
  const entry = db.entry(search, params, tables);
  const shown = useRef<readonly Listing[] | undefined>(undefined);
  useLayoutEffect(() => {
    shown.current = matches;
    return () => { shown.current = undefined; };
  }, [matches]);
  const { isCurrent } = store;
  const selectionFor = useCallback((row: Listing) => {
    if (shown.current !== matches || !isCurrent() || !observation.isCurrent() ||
        !matches.includes(row) || db.current(entry) !== rows) return undefined;
    return { id: row.id, offer: { source: row.source } };
  }, [matches, isCurrent, observation, db, entry, rows]);

  const selected = catalogs.find(item => item.source === store.page?.source);
  const offer = selected && listedOffer(store, selected.source);
  const details = useLiveQuery<{ payload: string }>(exact, [
    selected?.key ?? null, offer ? `app/${offer.id}/${architecture}/${offer.branch}` : null,
  ], tables);
  const pageCatalog = useMemo(() => {
    if (!selected || !offer || !details.length) return undefined;
    const row = listing(details[0].payload, selected.source);
    return {
      offeredFor: (current: StoreInventoryController) =>
        current.inventory === inventory && listedOffer(current, selected.source) === offer ? row : undefined,
    };
  }, [inventory, selected, offer, details]);

  return { matches, total: rows[0].total, pageCatalog, selectionFor };
});
