import { t, type Text } from "@rouge-kit/intl";
import { byteLabel, nameBytes } from "./byteNames.ts";
import type { FolderEntry, FolderSnapshot } from "./folderCache.ts";
import { shortenedRows } from "./folderRows.ts";

export function shownName(row: FolderEntry, snapshot: FolderSnapshot | undefined): string {
  return shortenedRows(snapshot)?.get(row.name)?.label ?? row.label ?? row.name;
}

// A leading dot by itself and a trailing dot are part of the name.
export function extension(name: string): string {
  const dot = name.lastIndexOf(".");
  return dot > 0 && dot < name.length - 1 ? name.slice(dot) : "";
}

// An escaped Linux name may end in a display-only collision marker.
// Read its real ending without treating that marker as part of it.
export function originalName(row: FolderEntry): string {
  return row.name.startsWith("\0") ? byteLabel(nameBytes(row.name)) : row.name;
}

// Use the name seen when editing began. A sibling arriving mid-edit can
// make the list show an extension that was hidden in the original field.
export function renameOptions(
  row: FolderEntry, draft: string, initialName: string,
): { readonly proposed: string; readonly both?: string } {
  const source = originalName(row);
  const retained = row.kind === "file" ? extension(source) : "";
  if (!retained || !draft || draft === "." || draft === "..") {
    return { proposed: draft };
  }

  const keepsSuffix = (name: string) => name.toLowerCase().endsWith(retained.toLowerCase());
  const hidden = source === row.name && initialName !== row.name;
  const literal = hidden && !keepsSuffix(draft) ? draft + retained : draft;
  if (!keepsSuffix(literal)) return { proposed: draft };

  // Pasting Map.png.jpg over just Map leaves Map.png.jpg.jpg in the field.
  // Drop the extra copy only for the two explicit choices, never silently.
  const stem = source.slice(0, -retained.length);
  const entered = literal.slice(0, -retained.length);
  const both = keepsSuffix(entered) && !keepsSuffix(stem) ? entered : literal;
  const typed = both.slice(0, -retained.length);
  const added = extension(typed).toLowerCase();
  if (/^\.(jpg|pdf|txt|png|md|sh|zip)$/.test(added) && !keepsSuffix(typed) && !stem.toLowerCase().endsWith(added)) {
    return { proposed: typed, both };
  }
  return { proposed: literal };
}

// Save As and New Folder accept the same spelling, but only Save can replace a file.
export function invalidName(name: string): Text | undefined {
  if (!name) return t`Enter a name.`;
  return name === "." || name === ".." ? t`Choose a name other than “.” or “..”.`
    : name.includes("/") ? t`A name can’t contain a slash (/).`
    : /[\0\uD800-\uDFFF]/u.test(name) ? t`This name contains an invalid character.`
    : Buffer.byteLength(name) > 255 ? t`Choose a shorter name.`
    : undefined;
}

// Check exact keys in the entire folder, including siblings hidden by search.
export function nameProblem(
  names: Pick<ReadonlySet<string>, "has">, name: string, original?: string,
): Text | undefined {
  if (name === original) return undefined;
  return invalidName(name) ?? (names.has(name) ? t`An item with this name already exists.` : undefined);
}
