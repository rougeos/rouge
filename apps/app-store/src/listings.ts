import type { AppSource } from "@rouge-kit/system";
import type { StoreInventoryController } from "./useStoreInventory.ts";

/** One record per Flatpak bundle. A component's desktop ID cannot identify a build. */
export interface CatalogEntry {
  readonly bundle: string;
  readonly name?: string;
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
        const { bundle, name, summary, description, artwork } = entry;
        branches.set(branch, { bundle, name, summary, description, artwork, source: source.name, id, branch });
      } else if (previous && (previous.name !== entry.name || previous.summary !== entry.summary ||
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
