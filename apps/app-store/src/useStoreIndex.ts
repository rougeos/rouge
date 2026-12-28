import { useCallback, useLayoutEffect, useMemo, useRef } from "react";
import { getDb, useLiveQuery, type LiveDb } from "@rouge-kit/live-query";
import { controller } from "@rouge-kit/react";
import type { AppSource } from "@rouge-kit/system";
import { catalogMarks, catalogSelection, isFlatPort, listedOffer, resolveListings, searchKeys, searchTerms, type CatalogEntry, type Listing } from "./listings.ts";
import type { StoreActionsController } from "./useStoreActions.ts";
import type { StoreCatalogsController } from "./useStoreCatalogs.ts";
import type { StoreInventoryController } from "./useStoreInventory.ts";

// A publication replaces one complete catalog in one transaction. Keep
// nonpreferred builds too, for the exact branch identified by Look.
// Payload is the resolved Listing without origin. Never save a List path.
export function createStoreIndex(db: LiveDb) {
  db.raw.exec(`
    CREATE TABLE IF NOT EXISTS store_catalogs(catalog TEXT PRIMARY KEY);
    CREATE TABLE IF NOT EXISTS store_listings(
      catalog TEXT NOT NULL, bundle TEXT NOT NULL, payload TEXT NOT NULL,
      ordinal INTEGER NOT NULL, chosen INTEGER NOT NULL, label TEXT NOT NULL, words TEXT NOT NULL,
      PRIMARY KEY(catalog, bundle));
    CREATE INDEX IF NOT EXISTS store_search ON store_listings(catalog, ordinal) WHERE chosen = 1;
    CREATE TABLE IF NOT EXISTS store_choices(
      catalog TEXT NOT NULL, id TEXT NOT NULL, bundle TEXT,
      PRIMARY KEY(catalog, id)) WITHOUT ROWID;
  `);
}

export function catalogKey(source: AppSource, architecture: string, locale: string) {
  const marks = catalogMarks(source);
  if (!marks) return undefined;
  // Old imports have no way to distinguish an absent app from a disputed
  // preferred branch. Preserve the distinction between FlatPort and namesakes.
  return JSON.stringify([source.name, marks.source, marks.catalog,
    source.branch.kind === "value" ? source.branch.value : "", architecture, locale, 3, isFlatPort(source)]);
}

// The importer serializes reads. Keep the identities it saw when it checked
// for a cache hit, so publication retires exactly those complete editions.
export function catalogEditions(db: LiveDb, source: AppSource) {
  return db.raw.all<{ catalog: string }>("SELECT catalog FROM store_catalogs WHERE json_extract(catalog,'$[0]') = ?",
    [source.name]).map(row => row.catalog);
}

// Replace the old rows and their completion records in the same transaction.
// Even an empty catalog has a completion record.
export function publishCatalog(db: LiveDb, source: AppSource, architecture: string, locale: string,
  entries: readonly CatalogEntry[], previous: readonly string[]) {
  const key = catalogKey(source, architecture, locale);
  if (!key) return;
  const { apps, rows } = resolveListings(source, architecture, entries);
  const chosen = new Set(rows);
  const preferred = new Map(rows.map(row => [row.id, row.bundle]));
  // NULL means we saw this ID, but couldn't resolve its preferred copy.
  const choices = Object.fromEntries([...apps.keys()].map(id => [id, preferred.get(id) ?? null]));
  const builds = [...apps.values()].flatMap(branches => [...branches.values()].filter(row => row !== undefined));
  const keys = searchKeys(builds, locale);
  db.transaction(() => {
    for (const edition of previous) {
      db.run("DELETE FROM store_choices WHERE catalog = ?", [edition], ["store_choices"]);
      db.run("DELETE FROM store_listings WHERE catalog = ?", [edition], tables);
      db.run("DELETE FROM store_catalogs WHERE catalog = ?", [edition], ["store_catalogs"]);
    }
    keys.forEach(({ row, name, words }, ordinal) => {
      const { origin, ...data } = row;
      db.run("INSERT INTO store_listings VALUES (?, ?, ?, ?, ?, ?, ?)",
        [key, row.bundle, JSON.stringify(data), ordinal, Number(chosen.has(row)), name, words], tables);
    });
    db.run("INSERT INTO store_choices SELECT ?, key, value FROM json_each(?)", [key, JSON.stringify(choices)], ["store_choices"]);
    db.run("INSERT INTO store_catalogs VALUES (?)", [key], ["store_catalogs"]);
  });
}

export interface StoreIndexController extends Pick<StoreCatalogsController, "matches" | "selectionFor"> {
  readonly total: number;
  /** Open by app ID, applying the service's order regardless of which listing matched. */
  readonly openFor: (row: Listing) => NonNullable<StoreInventoryController["page"]>["selection"] | undefined;
  readonly pageCatalog: Pick<NonNullable<StoreCatalogsController["pageCatalog"]>, "offeredFor"> | undefined;
}

// Join just the enabled current catalogs *before* ranking, counting or
// limiting. Count and page share one SQLite snapshot even past the end.
const search = `
  WITH hits AS MATERIALIZED (
    SELECT l.rowid AS ref, c.key AS origin, ordinal, instr(label, ?) = 1 AS prefix
    FROM json_each(?) c JOIN store_listings l ON l.catalog = c.value
    WHERE chosen = 1 AND NOT EXISTS (SELECT 1 FROM json_each(?) t WHERE instr(l.words, t.value) = 0)
  )`;
// A match from any source finds the app. Show the first copy in List,
// with both count and paging applied to distinct IDs, before loading payloads.
// SQLite takes ref and ordinal from the row supplying the single min().
// Each source has only one choice per ID, so there can be no tie.
const distinct = `
  WITH copies AS MATERIALIZED (
    SELECT l.rowid AS ref, c.key AS origin, o.id, l.ordinal, instr(l.label, ?) = 1 AS prefix,
      NOT EXISTS (SELECT 1 FROM json_each(?) t WHERE instr(l.words, t.value) = 0) AS hit
    FROM json_each(?) c JOIN store_choices o ON o.catalog = c.value
    JOIN store_listings l ON l.catalog = o.catalog AND l.bundle = o.bundle
  ), hits AS MATERIALIZED (
    SELECT ref, min(origin) AS origin, ordinal, sum(prefix * hit) > 0 AS prefix
    FROM copies GROUP BY id HAVING sum(hit)
  )`;
const page = `, page AS (
    SELECT * FROM hits ORDER BY prefix DESC, origin, ordinal LIMIT ? OFFSET ?
  )
  SELECT total, origin, payload FROM (SELECT count(*) AS total FROM hits)
  LEFT JOIN page ON true LEFT JOIN store_listings ON rowid = ref
  ORDER BY prefix DESC, origin, page.ordinal`;
const exact = "SELECT payload FROM store_listings WHERE catalog = ? AND bundle = ?";
const tables = ["store_listings"];
const choiceTables = ["store_listings", "store_catalogs", "store_choices"];

function listing(payload: string, catalog: { key: string; source: AppSource }): Listing {
  const row = JSON.parse(payload);
  return { ...row, origin: catalog.source, indexKey: JSON.stringify([catalog.key, row.bundle]) };
}

export interface CatalogView {
  readonly architecture: string;
  readonly locale: string;
}

// Both the subscription and the press use the same LiveDb entry. A
// publication can retire a choice before React has rendered its replacement.
function observation<T>(db: LiveDb, entry: ReturnType<LiveDb["entry"]>) {
  return {
    subscribe: (notify: () => void) => db.subscribe(entry, notify),
    current: () => db.current(entry) as readonly T[],
  };
}

export function offeredBranch(source: AppSource, id: string, branch: string, view: CatalogView) {
  const db = getDb();
  const key = catalogKey(source, view.architecture, view.locale);
  return observation<{ payload: string }>(db,
    db.entry(exact, [key ?? null, `app/${id}/${view.architecture}/${branch}`], tables));
}

// One primary-key lookup per enabled source, independent of search terms,
// result limits and import order. Include an unavailable source in its
// original place even when another window withdrew its catalog.
export function sourceOffers(sources: readonly AppSource[], visible: readonly AppSource[], id: string, view: CatalogView) {
  const enabled = sources.filter(source => source.isOn);
  const keys = enabled.map(source => visible.includes(source) &&
    !sources.some(other => other !== source && other.name === source.name)
    ? catalogKey(source, view.architecture, view.locale) : undefined);
  const db = getDb();
  const entry = db.entry(`
    SELECT c.key AS origin, s.catalog, o.id, l.payload
    FROM json_each(?) c LEFT JOIN store_catalogs s ON s.catalog = c.value
    LEFT JOIN store_choices o ON o.catalog = s.catalog AND o.id = ?
    LEFT JOIN store_listings l ON l.catalog = o.catalog AND l.bundle = o.bundle
    ORDER BY c.key`, [JSON.stringify(keys), id], choiceTables);
  type Copy = { origin: number; catalog: string | null; id: string | null; payload: string | null };
  return {
    ...observation<Copy>(db, entry),
    resolve(copies: readonly Copy[]) {
      const available: Listing[] = [];
      const unavailable: AppSource[] = [];
      let first: Listing | undefined;
      for (const { origin, catalog, id, payload } of copies) {
        const source = enabled[origin];
        if (catalog && payload) {
          const row = listing(payload, { key: catalog, source });
          available.push(row);
          if (!unavailable.length) first ??= row;
        } else if (!catalog || id !== null) {
          unavailable.push(source);
        }
      }
      return { available, unavailable, first };
    },
  };
}

/** Use the current local inventory. Its owner retires it synchronously
 * before a reread, including after a Watch change or reconnection. */
export const useStoreIndex = controller(function useStoreIndex(
  store: StoreInventoryController, observation: StoreActionsController["catalogs"],
  architecture: string, locale: string, query: string, offset = 0, limit = 24,
  options?: { readonly distinctApps: boolean; readonly sources?: readonly AppSource[] },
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
  const keys = JSON.stringify(catalogs.map(item => item.key));
  const filters = JSON.stringify(terms);
  const sql = (options?.distinctApps ? distinct : search) + page;
  const params = options?.distinctApps ? [needle, filters, keys, limit, offset] : [needle, keys, filters, limit, offset];
  const rows = useLiveQuery<{ total: number; origin: number; payload: string | null }>(sql, params, choiceTables);
  const matches = useMemo(() => rows.flatMap(row =>
    row.payload ? [listing(row.payload, catalogs[row.origin])] : []), [rows, catalogs, query, offset]);

  // A press can precede the render of either a new List or a new publication.
  const db = getDb();
  const entry = db.entry(sql, params, choiceTables);
  const shown = useRef<readonly Listing[] | undefined>(undefined);
  useLayoutEffect(() => {
    shown.current = matches;
    return () => { shown.current = undefined; };
  }, [matches]);
  const { isCurrent } = store;
  const selectionFor = useCallback((row: Listing) => {
    if (shown.current !== matches || !isCurrent() || !observation.isCurrent() ||
        !matches.includes(row) || db.current(entry) !== rows) return undefined;
    return catalogSelection(row);
  }, [matches, isCurrent, observation, db, entry, rows]);

  const sources = options?.sources ?? inventory?.sources;
  const openFor = useCallback((row: Listing) => {
    if (!selectionFor(row) || !inventory || !sources) return undefined;
    const { id } = row;
    if (inventory.apps.some(app => app.id === id)) return { id };
    const offers = sourceOffers(sources, inventory.sources, id, { architecture, locale });
    const { first } = offers.resolve(offers.current());
    return first ? catalogSelection(first) : { id };
  }, [selectionFor, inventory, sources, architecture, locale]);

  const selected = catalogs.find(item => item.source === store.page?.source);
  const offer = selected && listedOffer(store, selected.source);
  const details = useLiveQuery<{ payload: string }>(exact, [
    selected?.key ?? null, offer ? `app/${offer.id}/${architecture}/${offer.branch}` : null,
  ], tables);
  const pageCatalog = useMemo(() => {
    if (!selected || !offer || !details.length) return undefined;
    const row = listing(details[0].payload, selected);
    return {
      offeredFor: (current: StoreInventoryController) =>
        current.inventory === inventory && listedOffer(current, selected.source) === offer ? row : undefined,
    };
  }, [inventory, selected, offer, details]);

  return { matches, total: rows[0].total, pageCatalog, selectionFor, openFor };
});
