import type { AppSource, CatalogueOf } from "@rouge-kit/system";
import type { StoreInventoryController } from "./useStoreInventory.ts";

// FlatPort's hardware result describes a past test. Even a matching
// version and architecture cannot identify the current build (T851).
export interface FlatPortValidation {
  readonly wayland: "native" | "xwayland-required";
  readonly sandbox: "strict" | "disclosed";
  readonly disclosures: readonly string[];
  readonly tested?: {
    readonly tier: "gold" | "silver" | "compatible";
    readonly version: string;
    readonly architectures: readonly ("x86_64" | "aarch64")[];
    readonly date: string;
  };
}

/** One record per Flatpak bundle. A component's desktop ID cannot identify a build. */
export interface CatalogEntry {
  readonly bundle: string;
  readonly name?: string;
  readonly publisher?: string;
  /** Localized display label, if the catalog category is known. */
  readonly categoryLabel?: string;
  readonly summary?: string;
  readonly description?: string;
  /** The reader attaches the marks from Text, never from the component. */
  readonly flatport?: {
    readonly catalog: CatalogueOf;
    readonly bundle: string;
    readonly details: FlatPortValidation;
  };
  /** AppStream icon declarations. An omitted scale means one. */
  readonly artwork?: readonly {
    readonly type: string;
    readonly name: string;
    readonly width: number;
    readonly height: number;
    readonly scale?: number;
  }[];
}

interface Icon {
  readonly size: 64 | 128;
  readonly name: string;
}

export interface Listing extends Omit<CatalogEntry, "artwork" | "flatport"> {
  readonly flatport?: FlatPortValidation;
  /** The catalog and bundle primary key when read from the search index. */
  readonly indexKey?: string;
  /** Uncontested scale-one leaves in the source's icon folders. The files may be missing. */
  readonly artwork: readonly Icon[];
  readonly source: string;
  /** The exact List answer that supplied this catalog, even if the path is reused. */
  readonly origin: AppSource;
  readonly id: string;
  readonly branch: string;
}

// After a source changes, List can still point to the old supplier's
// catalog until Refresh succeeds, even when the catalog mark never changes.
export function catalogMarks(source: AppSource) {
  if (!source.isOn || source.mark.kind !== "value" || source.catalogue.kind !== "value") return undefined;
  const { mark, sourceMark } = source.catalogue.value;
  if (mark.kind !== "value" || sourceMark.kind !== "value" || sourceMark.value !== source.mark.value) return undefined;
  return { source: sourceMark.value, catalog: mark.value };
}

// List contains only image sources. T1600 checks FlatPort's address and
// keys on Refresh. Text checks the catalog's recorded supplier (T516).
// A title, an installed origin or a name in AppStream proves none of this.
export function isFlatPort(source: AppSource) {
  return source.name === "flatport" && source.isOurs === false;
}

// The same source name can later lead to a different address, even
// for an offer with the same app ID, branch and commit.
export function catalogSelection(row: Listing) {
  const marks = catalogMarks(row.origin);
  return marks && { id: row.id, offer: { source: row.source }, sourceMark: marks.source };
}

export function isCachedIconName(name: unknown): name is string {
  return typeof name === "string" && /^[A-Za-z0-9_-][A-Za-z0-9._-]{0,250}\.png$/.test(name);
}

// Take the cached name directly from the declaration. Keep claims
// even for a branch that loses search or has conflicting copies.
function declaredIcons(entry: CatalogEntry, owners: Map<string, string | undefined>): Icon[] {
  if (!entry.artwork?.length) return [];
  const icons = new Map<string, Icon>();
  for (const { type, name, width, height, scale = 1 } of entry.artwork) {
    if (type !== "cached" || scale !== 1 || (width !== 64 && width !== 128) || height !== width ||
        !isCachedIconName(name)) continue;
    const path = `${width}/${name}`;
    owners.set(path, owners.has(path) && owners.get(path) !== entry.bundle ? undefined : entry.bundle);
    icons.set(path, { size: width, name });
  }
  return [...icons.values()].sort((a, b) => a.size - b.size || (a.name < b.name ? -1 : a.name > b.name ? 1 : 0));
}

/** Pass the source from the List that started the read. A replacement can have
 *  the same path, timestamp and branches, but gets a new source object. */
export function resolveListings(source: AppSource, architecture: string, entries: readonly CatalogEntry[]) {
  const apps = new Map<string, Map<string, Listing | undefined>>();
  const owners = new Map<string, string | undefined>();
  const marks = catalogMarks(source);
  if (marks) {
    const acceptsTests = isFlatPort(source) && (architecture === "x86_64" || architecture === "aarch64");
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
      const artwork = declaredIcons(entry, owners);
      const record = entry.flatport;
      const flatport = acceptsTests && record?.catalog?.source === source.name &&
        record.catalog.sourceMark === marks.source && record.catalog.catalogueMark === marks.catalog &&
        record.bundle === entry.bundle ? record.details : undefined;
      const previous = branches.get(branch);
      if (!branches.has(branch)) {
        const { bundle, name, publisher, categoryLabel, summary, description } = entry;
        branches.set(branch, { bundle, name, publisher, categoryLabel, summary, description,
          artwork, flatport, origin: source, source: source.name, id, branch });
      } else if (previous && (previous.name !== entry.name || previous.summary !== entry.summary ||
          previous.publisher !== entry.publisher || previous.categoryLabel !== entry.categoryLabel ||
          previous.description !== entry.description || previous.artwork.length !== artwork.length ||
          artwork.some((icon, i) => icon.size !== previous.artwork[i].size || icon.name !== previous.artwork[i].name))) {
        // Trial rule: conflicting copies supply no details. Keep the branch
        // present so search cannot silently promote a different build.
        branches.set(branch, undefined);
      } else if (previous?.flatport && JSON.stringify(previous.flatport) !== JSON.stringify(flatport)) {
        // A disagreement about the test alone cannot change the offer or
        // its place in search. No later copy can restore the disputed test.
        branches.set(branch, { ...previous, flatport: undefined });
      }
    }
  }

  const preferred = source.branch.kind === "value" ? source.branch.value : undefined;
  const rows: Listing[] = [];
  for (const branches of apps.values()) {
    // Resolve only after every build has claimed its files. A size needs
    // one declared name and one owning bundle, regardless of input order.
    for (const [key, listing] of branches) {
      if (!listing?.artwork.length) continue;
      const artwork = listing.artwork.filter(({ size, name }, i, icons) =>
        icons[i - 1]?.size !== size && icons[i + 1]?.size !== size && owners.get(`${size}/${name}`) === listing.bundle);
      if (artwork.length !== listing.artwork.length) branches.set(key, { ...listing, artwork });
    }
    const branch = preferred && branches.has(preferred) ? preferred : branches.has("stable") ? "stable"
      : Array.from(branches.keys()).sort((a, b) => Buffer.compare(Buffer.from(a), Buffer.from(b)))[0];
    const listing = branches.get(branch);
    if (listing) {
      rows.push(listing);
    }
  }

  return { apps, rows };
}

export function prepareListings(source: AppSource, architecture: string, entries: readonly CatalogEntry[]) {
  const { apps, rows } = resolveListings(source, architecture, entries);
  const isCurrent = (store: StoreInventoryController) => !store.isStale &&
    store.inventory?.sources.includes(source) &&
    !store.inventory.sources.some(other => other !== source && other.name === source.name);
  return {
    rowsFor(store: StoreInventoryController): readonly Listing[] {
      return isCurrent(store) ? rows : [];
    },
    offeredFor(store: StoreInventoryController): Listing | undefined {
      if (!isCurrent(store)) {
        return undefined;
      }
      const offer = listedOffer(store, source);
      return offer && apps.get(offer.id)?.get(offer.branch);
    },
  };
}

export function listedOffer(store: StoreInventoryController, source: AppSource) {
  const page = store.page;
  if (store.isStale || page?.source !== source || page.offered?.kind !== "done") {
    return undefined;
  }
  // Look owns the branch and commit. Neither the search row nor the
  // installed copy says which build is offered now.
  const offer = page.offered.value;
  // Look gives all three fields the same reason for a missing catalog
  // or entry. A matching entry without a version says "not-given".
  const { name, developer, version } = offer;
  if (version.kind === "missing" && (version.reason === "no-catalogue" || version.reason === "not-listed") &&
      name.kind === "missing" && name.reason === version.reason &&
      developer.kind === "missing" && developer.reason === version.reason) return undefined;
  return offer;
}

/** Prepare once when the catalogs or language change, outside rendering.
 *  Each source contributes its search rows in catalog order. Only Look can
 *  say whether one of those rows also describes the offered build. */
export function prepareSearch(
  store: StoreInventoryController,
  catalogs: readonly ReturnType<typeof prepareListings>[],
  locale?: string,
) {
  const rows = catalogs.flatMap(catalog => catalog.rowsFor(store));
  return searchRows(store, searchKeys(rows, locale), [...rows].sort(displayOrder(locale)), locale);
}

function displayOrder(locale?: string) {
  const names = new Intl.Collator(locale, { numeric: true });
  return (a: Listing, b: Listing) => names.compare(a.name || a.id, b.name || b.id);
}

/** One read, one completed catalog per source. Keep text matches in List
 *  order, even when a later source finishes first. */
export function catalogSearch(store: StoreInventoryController, locale?: string) {
  const sources = store.inventory?.sources ?? [];
  const batches = sources.map<ReturnType<typeof searchKeys>>(() => []);
  let previous: readonly Listing[] = [];

  return (catalog: ReturnType<typeof prepareListings>) => {
    const rows = catalog.rowsFor(store);
    const index = rows.length ? sources.indexOf(rows[0].origin) : -1;
    if (index >= 0 && batches[index].length) throw new Error("Catalog already loaded");
    const compare = displayOrder(locale);
    const incoming = [...rows].sort(compare);
    const ordered = previous.length ? new Array<Listing>(previous.length + incoming.length) : incoming;
    if (previous.length) {
      // Never change an order already published. On ties use List order,
      // just like a stable sort over the full catalog.
      let i = 0, j = 0;
      for (let k = 0; k < ordered.length; k++) {
        const a = previous[i], b = incoming[j];
        const first = !b || (a && (compare(a, b) || sources.indexOf(a.origin) - index) < 0);
        ordered[k] = first ? previous[i++] : incoming[j++];
      }
    }
    // Each publication gets its own order. Reuse only the comparison
    // keys of earlier sources within this reading and language.
    const keys = searchKeys(rows, locale);
    const all = previous.length ? batches.flatMap((batch, i) => i === index ? keys : batch) : keys;
    const search = searchRows(store, all, ordered, locale);
    if (index >= 0) batches[index] = keys;
    previous = ordered;
    return search;
  };
}

// Normalize only the comparison keys. Keep spelling and bundle identity
// intact, and keep accents significant.
function fold(text: string, locale?: string) {
  return text.normalize("NFC").toLocaleLowerCase(locale).normalize("NFC");
}

export function searchKeys(rows: readonly Listing[], locale?: string) {
  return rows.map(row => ({
    row,
    name: fold(row.name || row.id, locale),
    words: fold([row.name, row.id, row.summary, row.publisher, row.description, row.categoryLabel].join(" "), locale),
  }));
}

export function searchTerms(query: string, locale?: string) {
  const needle = fold(query, locale).trim();
  return { needle, terms: needle ? needle.split(/\s+/) : [] };
}

function searchRows(
  store: StoreInventoryController, search: ReturnType<typeof searchKeys>, alphabetical: readonly Listing[], locale?: string,
) {
  const inventory = store.inventory;
  const rows = search.map(item => item.row);
  const isCurrent = (current: StoreInventoryController) => !current.isStale && current.inventory === inventory;

  return {
    allFor(current: StoreInventoryController): readonly Listing[] {
      return isCurrent(current) ? alphabetical : [];
    },
    matchesFor(current: StoreInventoryController, query: string): readonly Listing[] {
      if (!isCurrent(current)) {
        return [];
      }
      const { needle, terms } = searchTerms(query, locale);
      if (!needle) {
        return rows;
      }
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
