import { closeSync, openSync } from "node:fs";
import { identifyEntries } from "@rouge-kit/fs";

/** What a dialog that shows `names` of the folder `path` now would pass on. An empty name is the folder itself. */
export async function picked(path, names) {
  const fd = openSync(path, "r");
  try {
    const { directory, entries } = await identifyEntries(fd, names);
    return { folder: path, folderIdentity: directory, items: names.map((name, i) => ({ name, identity: name === "" ? directory : entries[i] })) };
  } finally {
    closeSync(fd);
  }
}
