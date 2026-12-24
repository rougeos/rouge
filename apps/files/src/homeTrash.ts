import type { FileHandle } from "node:fs/promises";
import type { TrashRecordResult } from "@rouge-kit/fs";
import { isNameKey, nameBytes, nameKey } from "./byteNames.ts";

// Borrowed for the operation. The OS provides the protected top-level
// directory. Files must not create a second bin when it is unavailable.
export interface HomeTrash {
  readonly directory: FileHandle;
  readonly key: string;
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

export function entryBytes(key: string) {
  return key.startsWith("\0") ? nameBytes(key) : Buffer.from(key);
}

export function originalPath(trash: HomeTrash, path: string, name: string) {
  const parts = path ? [...path.split("/"), name] : [name];
  if (!isNameKey(trash.key) || !parts.every(isNameKey) || parts[0] === trash.key) return;
  return Buffer.concat(parts.flatMap((part, i) => i ? [Buffer.from("/"), entryBytes(part)] : [entryBytes(part)]));
}

type ReadItem = Exclude<TrashRecordResult, { kind: "read" }>
  | { kind: "incomplete" }
  | { kind: "read"; target: TrashItem };

// A fresh Put Back starts here. A record from another app can have an
// absolute path, no identities, or a path that cannot be used inside Home.
export async function readTrashItem(trash: HomeTrash, key: string): Promise<ReadItem> {
  if (!isNameKey(trash.key) || !isNameKey(key)) return { kind: "invalidName" };
  const record = await trash.fs.readTrashRecord(trash.directory, entryBytes(key));
  if (record.kind !== "read") return record;
  const { path, parent, item } = record;
  if (!path?.length || !parent?.length || !item?.length) return { kind: "incomplete" };
  const parts = Buffer.from(path).toString("latin1").split("/").map(part => nameKey(Buffer.from(part, "latin1")));
  if (!parts.every(isNameKey) || parts[0] === trash.key) return { kind: "incomplete" };
  const name = parts.pop()!;
  return { kind: "read", target: { key, path: parts.join("/"), name, parent, item } };
}
