import type { ShowAnswer, ShownItem } from "@rouge-kit/apps";
import type { identifyEntries } from "@rouge-kit/fs";
import { isNameKey, nameKey } from "./byteNames.ts";
import type { FolderCache, FolderSnapshot } from "./folderCache.ts";
import { folderIndex } from "./folderRows.ts";
import { selectionProof } from "./selectionProof.ts";

export const noAnswer = { kind: "unconfirmed", reason: "noAnswer" } as const;
const noProof = { kind: "unconfirmed", reason: "noProof" } as const;
const changed = { kind: "changed" } as const;

export interface MeasuredItem {
  readonly path: string;
  readonly name: string;
  readonly listing: FolderSnapshot;
  readonly proof: string;
}

// Only the trusted service supplies these Files-relative bytes. Split before
// decoding: an undecodable component has its own key, never its label.
export async function matchItem(
  cache: FolderCache, { folder, name, was }: ShownItem, signal: AbortSignal, identify: typeof identifyEntries,
): Promise<MeasuredItem | ShowAnswer> {
  const parts = folder.length ? Buffer.from(folder).toString("latin1").split("/")
    .map(part => nameKey(Buffer.from(part, "latin1"))) : [];
  const key = nameKey(Buffer.from(name));
  if (!isNameKey(key) || !parts.every(isNameKey)) return noProof;
  const path = parts.join("/");
  const release = cache.subscribe(path, () => {});
  signal.addEventListener("abort", release, { once: true });
  try {
    await cache.prepareForOpen(path);
    if (signal.aborted) return noAnswer;
    const listing = cache.get(path);
    if (!listing || listing.error) {
      return listing?.error === "ENOENT" || listing?.error === "ENOTDIR" ? changed : noProof;
    }
    if (!folderIndex(listing).has(key)) return changed;
    const state = { path, selected: [key], direction: "ascending" } as const;
    const result = await cache.observeChoice(state, listing, signal, identify);
    if (signal.aborted) return noAnswer;
    const parent = result?.directory;
    const item = result?.entries[0];
    if (item?.kind === "missing") return changed;
    if (parent?.kind !== "identified" || item?.kind !== "identified") return noProof;
    if (Buffer.compare(parent.identity, was.folder.identity) || Buffer.compare(item.identity, was.item.identity)) {
      return changed;
    }
    const proof = selectionProof(state, { parent: parent.identity, items: [item.identity] });
    return proof ? { path, name: key, listing, proof } : noProof;
  } catch {
    return signal.aborted ? noAnswer : noProof;
  }
}
