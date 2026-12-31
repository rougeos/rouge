import type { Dirent } from "node:fs";
import type { FileHandle } from "node:fs/promises";
import type { EntryIdentity, TrashRecord, TrashRecordResult } from "@rouge-kit/fs";
import { isNameKey, nameBytes, nameKey } from "./byteNames.ts";
import type { FolderEntry } from "./folderCache.ts";

// Borrowed for the operation. The OS provides the protected top-level
// directory. Files must not create a second bin when it is unavailable.
export interface HomeTrash {
  readonly directory: FileHandle;
  readonly volume: string;
  readonly fs: Pick<typeof import("@rouge-kit/fs"), "identifyEntries" | "moveToTrash" | "readTrashRecord" | "putBack">;
}

// Keep the returned Trash name separate from the original Home path.
// An Undo retains this evidence even if the Trash name is reused.
export interface TrashItem {
  readonly key: string;
  readonly path: string;
  readonly name: string;
  readonly parent: Uint8Array;
  readonly item: Uint8Array;
}

export interface TrashEntry {
  readonly key: string;
  readonly kind: FolderEntry["kind"];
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
  | { kind: "incomplete" }
  | { kind: "read"; target: TrashItem };

// A fresh Put Back starts here. A record from another app can have an
// absolute path, no identities, or a path that cannot be used inside Home.
export async function readTrashItem(trash: HomeTrash, key: string): Promise<ReadItem> {
  if (!isNameKey(key)) return { kind: "invalidName" };
  const record = await trash.fs.readTrashRecord(trash.directory, entryBytes(key));
  if (record.kind !== "read") return record;
  const target = trashTarget(key, record);
  return target ? { kind: "read", target } : { kind: "incomplete" };
}

function trashTarget(key: string, record: TrashRecord): TrashItem | undefined {
  const { path, parent, item } = record;
  if (!path?.length || !parent?.length || !item?.length) return;
  const parts = Buffer.from(path).toString("latin1").split("/").map(part => nameKey(Buffer.from(part, "latin1")));
  if (!parts.every(isNameKey)) return;
  const name = parts.pop()!;
  return { key, path: parts.join("/"), name, parent, item };
}

// Keep the payload visible even if a record is missing or belongs to a previous occupant.
export function trashEntry(entry: Dirent<Buffer>, identity: EntryIdentity, record: TrashRecordResult): TrashEntry {
  const key = nameKey(entry.name);
  const kind = entry.isDirectory() ? "directory" : entry.isFile() ? "file" : entry.isSymbolicLink() ? "symlink" : "other";
  if (identity.kind !== "identified" || record.kind !== "read" || !record.item?.length
    || !Buffer.from(record.item).equals(identity.identity)) {
    return { key, kind, target: undefined, deletedAt: undefined };
  }
  // Kit checks the shape. Validate the calendar without assigning a zone to the local time.
  const time = record.deletedAt;
  const date = time && new Date(time + "Z");
  const deletedAt = date && Number.isFinite(date.getTime()) && date.toISOString().slice(0, 19) === time ? time : undefined;
  return { key, kind, target: trashTarget(key, record), deletedAt };
}
