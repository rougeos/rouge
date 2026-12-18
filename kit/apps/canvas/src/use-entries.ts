// The entries the canvas shows, loaded from the entry files and loaded again when the list of files
// or one of them changes (hot reload). The window (canvas.tsx), agent mode and snapshot mode share it.
import { useEffect, useState } from "react";
import { instantly } from "@rouge-kit/react";
import { loadEntries, type EntryFile, type Loaded } from "./entries.ts";

export function useEntries(initial: EntryFile[]) {
  // The list as last read (discover.mjs) when the canvas mounts again after a hot update of its
  // own components; `initial`, imported once at launch, would drop the files added since (T192).
  const current = (): EntryFile[] => (globalThis as any).__canvasFileList ?? initial;
  const [loaded, setLoaded] = useState<Loaded>(() => ({ files: current(), items: [], errors: [] }));
  const [version, setVersion] = useState(0);
  useEffect(() => {
    let live = true;
    // Loads can overlap (a file's own update and the list's, when a file is added or deleted):
    // only the latest one started lands, so an older list read before a change cannot win.
    let latest = 0;
    const load = (files: EntryFile[]) => {
      const n = ++latest;
      return loadEntries(files).then((l) => {
        if (!live || n !== latest) return;
        // Dev mode times the save from here (the next commit carries it) ...
        (globalThis as any).__scheduleRefresh?.();
        // ... and reloaded entries land at once: their remounted elements do not replay
        // their entrances.
        instantly(() => {
          setLoaded(l);
          setVersion((v) => v + 1);
        });
      });
    };
    load(current());
    // The list of entry files changed, or one of them did (hot reload).
    (globalThis as any).__canvasFiles = (files: EntryFile[]) => load(files);
    return () => { live = false; };
  }, []);
  return { loaded, version };
}
