import { join } from "node:path";
import type { Offer } from "@rouge-kit/react";
import type { FolderEntry } from "./folderCache.ts";

/** What a row of `path`, a folder of Files, carries when it is dragged out of the window: a file or
 *  a folder as its absolute path, to be copied by whoever takes it. A link or anything else carries
 *  nothing, as with Copy, and neither does an item whose name, or whose folder's name, is not text:
 *  there is no path to hand on. A table or a grid asks this of every row, so keep what is returned:
 *  a new one is asked all over again. */
export function dragOffer(home: string, path: string) {
  const folder = join(home, path, ".");
  const isText = !folder.includes("\0");
  return ({ name, kind }: FolderEntry): Offer | undefined =>
    isText && (kind === "file" || kind === "directory") && !name.startsWith("\0")
      ? { files: [`${folder}/${name}`] } : undefined;
}
