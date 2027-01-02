import { useMemo } from "react";
import { controller } from "@rouge-kit/react";
import { folders, useSystemValue, type FolderPath } from "@rouge-kit/system";
import { byteLabel, nameKey } from "./byteNames.ts";

interface Destination {
  readonly kind: "documents" | "downloads" | "projects";
  readonly path: string;
  readonly displayPath: string;
}

export interface StandardFoldersController {
  readonly isPending: boolean;
  readonly destinations: readonly Destination[];
  readonly hints: readonly string[] | undefined;
}

// A single undecodable name makes the whole path bytes. Encode each
// component separately to get the exact keys used by the listings.
export function folderKey(path: FolderPath): string {
  if (typeof path === "string") {
    return path;
  }
  const bytes = Buffer.from(path);
  const keys = [];
  let start = 0;
  for (let end = 0; end <= bytes.length; end++) {
    if (end === bytes.length || bytes[end] === 47) {
      keys.push(nameKey(bytes.subarray(start, end)));
      start = end + 1;
    }
  }
  return keys.join("/");
}

function destination(kind: Destination["kind"], path: FolderPath): Destination {
  return { kind, path: folderKey(path), displayPath: typeof path === "string" ? path : byteLabel(Buffer.from(path)) };
}

// Kit observes the account once across browser windows and dialogs. It
// supplies only existing destinations inside the Files folder, following redirects.
export const useStandardFolders = controller(function useStandardFolders(): StandardFoldersController {
  const source = useSystemValue(folders.standard);
  return useMemo(() => {
    const isPending = source.kind === "unknown";
    const places = new Map<string, Destination>();
    if (source.kind === "value") {
      for (const kind of ["documents", "downloads", "projects"] as const) {
        const path = source.value[kind];
        if (path !== undefined) {
          const place = destination(kind, path);
          if (!places.has(place.path)) {
            places.set(place.path, place);
          }
        }
      }
    }
    return { isPending, destinations: [...places.values()], hints: isPending ? undefined : [...places.keys()] };
  }, [source]);
});
