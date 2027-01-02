// The watches on the Trash's folders, for the view that lists it and for the count that is told
// without a window (trashStatus.ts).
import { watch, type FSWatcher } from "node:fs";
import { lstat } from "node:fs/promises";
import { join } from "node:path";
import { log } from "@rouge-kit/react";

// Each folder, and the names in it that are watched themselves.
const FOLDERS = [["", ["trash"]], ["trash", ["files", "info"]], ["trash/files", []], ["trash/info", []]] as const;

// Watched before each read, so that a change during it is read too. The watches stay while the
// folders are the same ones, and move when one is made, replaced or removed.
export class TrashWatch {
  private watchers: FSWatcher[] = [];
  private watched = "";

  constructor(private readonly onChange: () => void) {}

  /** False where a folder that is there could not be watched, so a change in it would go unseen. */
  async follow(volume: string, signal: AbortSignal) {
    const paths = FOLDERS.map(([path]) => join(volume, path));
    const found = await Promise.all(paths.map(path => lstat(path).then(info => `${info.dev}:${info.ino}`, () => "")));
    signal.throwIfAborted();
    const next = found.join();
    if (next === this.watched) return true;
    this.close();
    let isComplete = true;
    for (const [index, path] of paths.entries()) {
      const children: readonly string[] = FOLDERS[index][1];
      try {
        const watcher = watch(path, { persistent: false }, (_, name) => {
          // A folder made again can have the number of the one it replaces.
          if (name && children.includes(String(name))) this.watched = "";
          this.onChange();
        });
        watcher.on("error", () => {
          watcher.close();
          this.watched = "";
        });
        this.watchers.push(watcher);
      } catch {
        // A folder that is not there is watched through the one above it.
        if (!found[index]) continue;
        log("[Files] Unable to watch Trash");
        isComplete = false;
      }
    }
    if (isComplete) this.watched = next;
    return isComplete;
  }

  close() {
    for (const watcher of this.watchers) watcher.close();
    this.watchers = [];
    this.watched = "";
  }
}
