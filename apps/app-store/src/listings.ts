import type { AppSource } from "@rouge-kit/system";
import type { StoreInventoryController } from "./useStoreInventory.ts";

/** One record per Flatpak bundle. A component's desktop ID cannot identify a build. */
export interface CatalogEntry {
  readonly bundle: string;
  readonly name?: string;
  readonly publisher?: string;
  /** Localized display label, if the catalog category is known. */
  readonly categoryLabel?: string;
  readonly summary?: string;
  readonly description?: string;
  readonly artwork?: string;
}

interface Listing extends CatalogEntry {
  readonly source: string;
  readonly id: string;
  readonly branch: string;
}

/** Pass the source from the List that started the read. A replacement can have
 *  the same path, timestamp and branches, but gets a new source object. */
export function prepareListings(source: AppSource, architecture: string, entries: readonly CatalogEntry[]) {
  const apps = new Map<string, Map<string, Listing | undefined>>();
  if (source.isOn && source.catalogue.kind === "value") {
    for (const entry of entries) {
      const [kind, id, arch, branch, extra] = entry.bundle.split("/");
      if (kind !== "app" || !id || !arch || arch !== architecture || !branch || extra !== undefined || /\s/.test(entry.bundle)) {
        continue;
      }
      let branches = apps.get(id);
      if (!branches) {
        branches = new Map();
        apps.set(id, branches);
      }
      const previous = branches.get(branch);
      if (!branches.has(branch)) {
        const { bundle, name, publisher, categoryLabel, summary, description, artwork } = entry;
        branches.set(branch, { bundle, name, publisher, categoryLabel, summary, description, artwork, source: source.name, id, branch });
      } else if (previous && (previous.name !== entry.name || previous.summary !== entry.summary ||
          previous.publisher !== entry.publisher || previous.categoryLabel !== entry.categoryLabel ||
          previous.description !== entry.description || previous.artwork !== entry.artwork)) {
        // Trial rule: conflicting copies supply no details. Keep the branch
        // present so search cannot silently promote a different build.
        branches.set(branch, undefined);
      }
    }
  }

  const preferred = source.branch.kind === "value" ? source.branch.value : undefined;
  const rows: Listing[] = [];
  for (const branches of apps.values()) {
    const branch = preferred && branches.has(preferred) ? preferred : branches.has("stable") ? "stable"
      : Array.from(branches.keys()).sort((a, b) => Buffer.compare(Buffer.from(a), Buffer.from(b)))[0];
    const listing = branches.get(branch);
    if (listing) {
      rows.push(listing);
    }
  }

  return {
    rowsFor(store: StoreInventoryController): readonly Listing[] {
      return !store.isStale && store.inventory?.sources.includes(source) ? rows : [];
    },
    offeredFor(store: StoreInventoryController): Listing | undefined {
      const page = store.page;
      if (store.isStale || page?.source !== source || page.offered?.kind !== "done") {
        return undefined;
      }
      // Look owns the branch and commit. Neither the search row nor the
      // installed copy says which build is offered now.
      const offer = page.offered.value;
      return apps.get(offer.id)?.get(offer.branch);
    },
  };
}

/** Prepare once when the catalogs or language change, outside rendering.
 *  Each source contributes its search rows in catalog order. Only Look can
 *  say whether one of those rows also describes the offered build. */
export function prepareSearch(
  store: StoreInventoryController,
  catalogs: readonly ReturnType<typeof prepareListings>[],
  locale?: string,
) {
  const inventory = store.inventory;
  const rows = catalogs.flatMap(catalog => catalog.rowsFor(store));
  // Normalize only the comparison keys. Keep spelling and bundle identity
  // intact, and keep accents significant.
  const fold = (text: string) => text.normalize("NFC").toLocaleLowerCase(locale).normalize("NFC");
  const search = rows.map(row => ({
    row,
    name: fold(row.name || row.id),
    words: fold([row.name, row.id, row.summary, row.publisher, row.description, row.categoryLabel].join(" ")),
  }));
  const names = new Intl.Collator(locale, { numeric: true });
  const alphabetical = [...rows].sort((a, b) => names.compare(a.name || a.id, b.name || b.id));
  const isCurrent = (current: StoreInventoryController) => !current.isStale && current.inventory === inventory;

  return {
    allFor(current: StoreInventoryController): readonly Listing[] {
      return isCurrent(current) ? alphabetical : [];
    },
    matchesFor(current: StoreInventoryController, query: string): readonly Listing[] {
      if (!isCurrent(current)) {
        return [];
      }
      const needle = fold(query).trim();
      if (!needle) {
        return rows;
      }
      const terms = needle.split(/\s+/);
      const prefix: Listing[] = [];
      const other: Listing[] = [];
      for (const item of search) {
        if (terms.every(term => item.words.includes(term))) {
          (item.name.startsWith(needle) ? prefix : other).push(item.row);
        }
      }
      return prefix.concat(other);
    },
  };
}
