// Visible Store icons and the open app's larger picture (T1036).
import { useLayoutEffect, useRef, useState } from "react";
import { decodeAppIcon } from "@rouge-kit/components/app-icons";
import { readPixels } from "@rouge-kit/pictures";
import { controller, type DecodedImage } from "@rouge-kit/react";
import { appFolders, catalogueOf, readCatalogueArt, type CatalogueOf } from "@rouge-kit/system";
import { isCachedIconName, type Listing, type prepareListings } from "./listings.ts";
import { CatalogChanged, CatalogInterrupted, catalogRetry, checkCatalog, withCatalogFile } from "./readCatalog.ts";
import type { StoreInventoryController } from "./useStoreInventory.ts";

/** A missing file returns undefined. Each image transfers one release to the controller. */
export type ReadIcon = (
  listing: Listing, variant: Listing["artwork"][number], target: 64 | 128, signal: AbortSignal,
) => Promise<DecodedImage | undefined>;

// A second window or a remount must still count readers closing in the
// first. Keep the same two slots through both transfer and decoding.
const active = new Set<Promise<void>>();

export async function readCatalogIcon(
  listing: Listing, variant: Listing["artwork"][number], target: 64 | 128, signal: AbortSignal, decode = readPixels,
): Promise<DecodedImage | undefined> {
  signal.throwIfAborted();
  const { cache } = appFolders();
  const catalog = listing.origin.isOn && catalogueOf(listing.origin);
  if (!cache || !catalog || catalog.source !== listing.source || !isCachedIconName(variant.name)) {
    return undefined;
  }
  while (active.size >= 2) {
    await Promise.race(active);
    signal.throwIfAborted();
  }
  let release!: () => void;
  const slot = new Promise<void>(resolve => { release = resolve; });
  active.add(slot);
  let image: DecodedImage | undefined;
  try {
    // The service looks in the folder of the declaration, even when a
    // smaller picture is being used for the page or a larger one for a row.
    const result = await readCatalogueArt(variant.size, catalog, [variant.name], { signal });
    signal.throwIfAborted();
    if (result.kind !== "done") {
      checkCatalog(result);
      throw new Error("Incomplete catalog artwork");
    }
    const { art } = result.pictures[0];
    if (art?.kind !== "png") {
      return undefined;
    }
    await withCatalogFile(cache, art.bytes, signal, async file => {
      const picture = await decode({
        file, size: { width: target, height: target }, fit: "contain", formats: ["png"], isBackground: target === 64, signal,
      });
      // The decoder owns the dimensions. The declaration says nothing
      // about the size or shape of the pixels in this file: they are looked
      // at as every app's icon is, for the shape AppIcon draws it in.
      if (picture.kind === "pixels") {
        const made = decodeAppIcon(picture.pixels);
        image = made.kind === "decoded" ? made.image : undefined;
      }
    });
    return image;
  } catch (error) {
    image?.release();
    throw error;
  } finally {
    active.delete(slot);
    release();
  }
}

export interface StoreIconsController {
  /** Borrowed until the row leaves view. */
  readonly results: ReadonlyMap<Listing, DecodedImage>;
  readonly page: DecodedImage | undefined;
}

type Key = Listing | string;
interface Job {
  listing: Listing;
  readonly offer: NonNullable<StoreInventoryController["page"]>["offered"];
  readonly read: ReadIcon;
  readonly request: AbortController;
  started: boolean;
  variant: number;
  retry?: ReturnType<typeof catalogRetry>;
  image?: DecodedImage;
}

function retire(job: Job) {
  job.request.abort();
  job.image?.release();
}

function isSameCatalogue(old: Listing["origin"], next: Listing["origin"]) {
  if (old === next) {
    return true;
  }
  const before = catalogueOf(old);
  const after = catalogueOf(next);
  return !!before && old.name === next.name && before.sourceMark === after?.sourceMark &&
    before.catalogueMark === after?.catalogueMark;
}

/** Pass the prepared visible rows, the selected catalog and a stable reader. */
export const useStoreIcons = controller(function useStoreIcons(
  store: StoreInventoryController,
  visible: readonly Listing[],
  catalog: Pick<ReturnType<typeof prepareListings>, "offeredFor"> | undefined,
  read: ReadIcon = readCatalogIcon,
  readOnlyPage?: Listing,
  /** The page shows its last answer while the next is read: what was read for it stays. */
  isHeld = false,
): StoreIconsController {
  const queue = useRef({ jobs: new Map<Key, Job>(), active: 0, store, rechecked: new Map<string, CatalogueOf>(), wasHeld: false });
  const [shown, setShown] = useState(() => new Map<Key, Job>());
  const page = catalog?.offeredFor(store) ?? (!store.isStale && readOnlyPage?.origin === store.page?.source ? readOnlyPage : undefined);
  const wanted = new Map<Key, Listing>();
  if (isHeld) {
    for (const [key, job] of queue.current.jobs) wanted.set(key, job.listing);
  } else if (page?.artwork.length) wanted.set("page", page);
  if (!isHeld && !store.isStale) {
    // If two visible rows claim a key, keep them separate by object identity.
    const unique = new Map<string, boolean>();
    for (const { indexKey } of visible) {
      if (indexKey) {
        unique.set(indexKey, !unique.has(indexKey));
      }
    }
    for (const row of visible) {
      if (row.artwork.length && store.inventory?.sources.includes(row.origin)) {
        wanted.set(row.indexKey && unique.get(row.indexKey) ? row.indexKey : row, row);
      }
    }
  }
  const matches = (job: Job, key: Key, row: Listing) => {
    if (job.request.signal.aborted || job.read !== read) {
      return false;
    }
    if (isHeld) {
      return true;
    }
    const old = job.listing;
    // The answer after a held one has new rows and new sources. Its pictures are the held
    // ones where the catalogue and the bundle are.
    const isNextAnswer = queue.current.wasHeld;
    if (key === "page" && !isNextAnswer) {
      return old === row && job.offer === store.page?.offered;
    }
    // The index gives each view fresh press targets. Only a completed
    // result image can follow its catalog and bundle into the next view. The answer after
    // held rows has new sources too, for the same catalogues.
    return old === row || (job.image !== undefined &&
      (isNextAnswer ? isSameCatalogue(old.origin, row.origin) : old.origin === row.origin) &&
      old.bundle === row.bundle && old.branch === row.branch && old.artwork.length === row.artwork.length &&
      old.artwork.every((icon, i) => icon.size === row.artwork[i].size && icon.name === row.artwork[i].name));
  };

  useLayoutEffect(() => {
    const work = queue.current;
    return () => {
      work.jobs.forEach(retire);
      work.jobs.clear();
    };
  }, []);

  useLayoutEffect(() => {
    const work = queue.current;
    work.store = store;
    const next = new Map<Key, Job>();
    for (const [key, listing] of wanted) {
      const old = work.jobs.get(key);
      const isKept = old && matches(old, key, listing);
      if (isKept) {
        // A held job stays as it was read. One that follows into a new answer is that row's.
        if (!isHeld) Object.assign(old, { listing, offer: key === "page" ? store.page?.offered : undefined });
      }
      next.set(key, isKept ? old : {
        listing, read, offer: key === "page" ? store.page?.offered : undefined,
        request: new AbortController(), started: false, variant: 0,
      });
    }
    let removed = false;
    for (const [key, job] of work.jobs) {
      if (next.get(key) === job) continue;
      retire(job);
      if (job.image) removed = true;
    }
    work.jobs = next;
    work.wasHeld = isHeld;
    function publish() {
      setShown(new Map([...work.jobs].filter(([, job]) => job.image)));
    }
    if (removed) publish();

    // Canceled reads occupy their slots until they actually settle. Always
    // take the next job from the latest view, with the open app first.
    function fill() {
      for (const [key, job] of work.jobs) {
        if (work.active >= 2) return;
        if (job.started) continue;
        job.started = true;
        work.active++;
        void load(job, key === "page").finally(() => {
          work.active--;
          fill();
        });
      }
    }
    async function load(job: Job, isPage: boolean) {
      const { listing } = job;
      const { signal } = job.request;
      const variants = isPage ? listing.artwork.toReversed() : listing.artwork;
      for (; job.variant < variants.length; job.variant++) {
        if (signal.aborted) return;
        let image: DecodedImage | undefined;
        try {
          image = await job.read(listing, variants[job.variant], isPage ? 128 : 64, signal);
        } catch (error) {
          if (error instanceof CatalogInterrupted && !signal.aborted) {
            job.retry ??= catalogRetry(signal);
            job.retry(() => {
              job.started = false;
              fill();
            });
          }
          if (error instanceof CatalogChanged && !signal.aborted && work.store.isCurrent()) {
            // One local recheck per disputed edition, however many rows
            // lost their icons. Don't loop if List still names it.
            const before = work.rechecked.get(listing.source);
            const now = catalogueOf(listing.origin);
            if (now && (before?.sourceMark !== now.sourceMark || before.catalogueMark !== now.catalogueMark)) {
              work.rechecked.set(listing.source, now);
              work.store.recheckLocal();
            }
          }
          return;
        }
        if (!image) continue;
        if (signal.aborted) image.release();
        else {
          job.image = image;
          publish();
        }
        return;
      }
    }
    // A strict mount can withdraw all the work before the first read.
    queueMicrotask(fill);
  });

  // A new selection must hide the old answer before effects run.
  const results = new Map<Listing, DecodedImage>();
  let image: DecodedImage | undefined;
  for (const [key, row] of wanted) {
    const job = shown.get(key);
    if (!job?.image || !matches(job, key, row)) continue;
    if (key === "page") image = job.image;
    else results.set(row, job.image);
  }
  return { results, page: image };
});
