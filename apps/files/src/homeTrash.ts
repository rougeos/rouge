import { constants, type Dirent } from "node:fs";
import { lstat, open, type FileHandle } from "node:fs/promises";
import { join } from "node:path";
import type { EntryIdentity, TrashRecord, TrashRecordResult } from "@rouge-kit/fs";
import { isNameKey, nameBytes, nameKey } from "./byteNames.ts";
import type { FolderEntry } from "./folderCache.ts";
import { movedItem } from "./transferProducer.ts";

// Borrowed for the operation. The OS provides the protected top-level
// directory. Files must not create a second bin when it is unavailable.
export interface HomeTrash {
  readonly directory: FileHandle;
  readonly volume: string;
  readonly fs: Pick<typeof import("@rouge-kit/fs"), "identifyEntries" | "moveToTrash" | "readTrashRecord" | "putBack" | "removeFromTrash">;
}

// Keep the returned Trash name separate from the original path in Files.
// An Undo retains this evidence even if the Trash name is reused.
export interface TrashItem {
  readonly key: string;
  readonly path: string;
  readonly name: string;
  readonly parent: Uint8Array;
  readonly item: Uint8Array;
}

// Kit can mark an item before the first deletion or fail to save a mark.
// Only warn that contents may be missing. Absence says nothing.
interface TrashWarning {
  readonly isPartial?: true;
}

export interface TrashEntry extends TrashWarning {
  readonly key: string;
  readonly kind: FolderEntry["kind"];
  /** Which item this row was read from, where the system can say. */
  readonly identity: Uint8Array | undefined;
  readonly target: TrashItem | undefined;
  readonly deletedAt: string | undefined;
}

export function entryBytes(key: string) {
  return key.startsWith("\0") ? nameBytes(key) : Buffer.from(key);
}

export function originalPath(path: string, name: string) {
  const parts = path ? [...path.split("/"), name] : [name];
  if (!parts.every(isNameKey)) return;
  return Buffer.concat(parts.flatMap((part, i) => i ? [Buffer.from("/"), entryBytes(part)] : [entryBytes(part)]));
}

type ReadItem = Exclude<TrashRecordResult, { kind: "read" }>
  | (({ kind: "incomplete" } | { kind: "read"; target: TrashItem }) & TrashWarning);

// A fresh Put Back starts here. A record from another app can have an
// absolute path, no identities, or a path that cannot be used inside the Files folder.
export async function readTrashItem(trash: HomeTrash, key: string): Promise<ReadItem> {
  if (!isNameKey(key)) return { kind: "invalidName" };
  const name = entryBytes(key);
  const record = await trash.fs.readTrashRecord(trash.directory, name);
  if (record.kind !== "read") return record;
  const target = trashTarget(key, record);
  const result: ReadItem = target ? { kind: "read", target } : { kind: "incomplete" };
  if (record.isPartial !== true || !record.item?.length) {
    return result;
  }

  // A new occupant can have the same name. Check a marked item in the
  // current files folder. Put Back still checks the item itself.
  const path = join(trash.volume, "trash");
  const root = process.platform === "linux" ? `/proc/self/fd/${trash.directory.fd}` : path;
  const files = join(root, "files");
  const flags = constants.O_DIRECTORY | constants.O_NOFOLLOW | constants.O_RDONLY;
  const directory = await open(files, flags).catch(() => undefined);
  if (!directory) {
    return result;
  }
  try {
    const before = await directory.stat({ bigint: true });
    const status = await movedItem({ directory, name }, record.item, trash.fs.identifyEntries);
    if (status !== "confirmed") {
      return result;
    }
    const top = await trash.directory.stat({ bigint: true });
    const current = await lstat(path, { bigint: true }).catch(() => undefined);
    const after = await lstat(files, { bigint: true }).catch(() => undefined);
    if (current?.dev === top.dev && current.ino === top.ino && before.dev === top.dev
      && after?.dev === before.dev && after.ino === before.ino && after.ctimeNs === before.ctimeNs) {
      return { ...result, isPartial: true };
    }
    return result;
  } finally {
    await directory.close().catch(() => {});
  }
}

function trashTarget(key: string, record: TrashRecord): TrashItem | undefined {
  const { path, parent, item } = record;
  if (!path?.length || !parent?.length || !item?.length) return;
  const parts = Buffer.from(path).toString("latin1").split("/").map(part => nameKey(Buffer.from(part, "latin1")));
  if (!parts.every(isNameKey)) return;
  const name = parts.pop()!;
  return { key, path: parts.join("/"), name, parent, item };
}

export function entryKind(entry: Pick<Dirent, "isDirectory" | "isFile" | "isSymbolicLink">): FolderEntry["kind"] {
  return entry.isDirectory() ? "directory" : entry.isFile() ? "file" : entry.isSymbolicLink() ? "symlink" : "other";
}

// Keep the payload visible even if a record is missing or belongs to a previous occupant.
export function trashEntry(entry: Dirent<Buffer>, found: EntryIdentity, record: TrashRecordResult): TrashEntry {
  const key = nameKey(entry.name);
  const kind = entryKind(entry);
  const identity = found.kind === "identified" && found.identity.length ? found.identity : undefined;
  if (!identity || record.kind !== "read" || !record.item?.length || !Buffer.from(record.item).equals(identity)) {
    return { key, kind, identity, target: undefined, deletedAt: undefined };
  }
  // Kit checks the shape. Validate the calendar without assigning a zone to the local time.
  const time = record.deletedAt;
  const date = time && new Date(time + "Z");
  const deletedAt = date && Number.isFinite(date.getTime()) && date.toISOString().slice(0, 19) === time ? time : undefined;
  const row: TrashEntry = { key, kind, identity, target: trashTarget(key, record), deletedAt };
  return record.isPartial === true ? { ...row, isPartial: true } : row;
}
