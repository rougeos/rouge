// The canvas app's side of the control API (packages/canvas/node/control/server.mjs): the
// server, in the same thread, reads the entries and the stage settings and changes them through
// this bridge, `globalThis.__kitCanvasApp`. Both the window the owner uses (canvas.tsx) and the
// headless agent stage (agentCanvas.tsx) register it.
import { useEffect, useRef } from "react";
import { instantly, native, stats } from "@rouge-kit/react";
import { knobStore, setKnobs } from "@rouge-kit/canvas";
import type { Loaded, Item } from "./entries.ts";
import type { Settings } from "./state.ts";

export interface Bridge {
  /** What the entries were loaded from, the entry files with them (`loaded.files`). */
  loaded: Loaded;
  version: number;
  settings: Settings;
  current: Item | undefined;
  frameSize: readonly [number, number] | null;
  /** The frame takes the entry's laid-out size (size `content`): the agent canvas's window is
   *  fitted to the frame as drawn, not to `frameSize`. */
  isContentFit?: boolean;
  set: (p: Partial<Settings>) => void;
  /** The canvas's own zoom, about the stage's centre (canvas.tsx); without it, the setting. */
  zoomTo?: (s: number) => void;
}

type Patch = Partial<Settings> & { zoom?: number };

export function useControl(b: Bridge) {
  const ref = useRef(b);
  ref.current = b;
  const waiters = useRef<(() => void)[]>([]);
  // Resolve the server's waits once the change has been committed.
  useEffect(() => {
    const w = waiters.current.splice(0);
    for (const f of w) f();
  });
  useEffect(() => {
    let lastEntry: string | undefined;
    (globalThis as any).__kitCanvasApp = {
      info() {
        const c = ref.current;
        if (c.current?.id !== lastEntry) {
          // Knobs belong to the entry they were set on.
          if (lastEntry !== undefined) setKnobs({}, true);
          lastEntry = c.current?.id;
        }
        const k = knobStore();
        return {
          loaded: c.version > 0,
          version: c.version,
          files: c.loaded.files.map((f) => ({ file: f.file, rel: f.rel })),
          items: c.loaded.items.map((i) => ({ id: i.id, title: i.title, group: i.group, file: i.rel, size: i.entry.size ?? "free", background: i.entry.background ?? "window", moving: i.entry.moving ?? [], hidden: i.entry.hidden ?? false })),
          errors: c.loaded.errors.map((e) => ({ file: e.rel, message: e.message })),
          settings: c.settings,
          current: c.current?.id ?? null,
          frameSize: c.frameSize,
          isContentFit: c.isContentFit ?? false,
          knobs: { schema: k.schema, values: k.values },
          // The reconciler's counters: batches sent, their size, commit time.
          stats: { ...stats },
          // An assistive client reads the window's accessibility tree, which the window then
          // keeps up to date in every frame (`health`, docs/canvas-control.md).
          assistive: (native.stats() as Record<string, unknown>).assistive === true,
        };
      },
      set(p: Patch) {
        const { zoom, ...rest } = p;
        if (zoom !== undefined && !(zoom >= 0.25 && zoom <= 8)) throw new Error("zoom is from 0.25 to 8 (25 to 800%)");
        // What the control API changes lands at once: the entry's transitions must not play
        // because the stage changed under it.
        return new Promise<void>((resolve) => {
          const c = ref.current;
          const zoomed = zoom !== undefined && zoom !== c.settings.scale;
          const changed = Object.keys(rest).length > 0 || zoomed;
          if (!changed) return resolve();
          waiters.current.push(resolve);
          instantly(() => {
            if (Object.keys(rest).length) c.set(rest);
            if (zoomed) (c.zoomTo ? c.zoomTo(zoom!) : c.set({ scale: zoom }));
          });
        });
      },
      setKnobs(values: Record<string, unknown>) {
        // Only the entry re-renders (not this component), so no effect here marks the commit;
        // the server waits for commits to stop and the frame to settle.
        setKnobs(values);
        return Promise.resolve();
      },
      commits: () => stats.commits,
    };
  }, []);
}
