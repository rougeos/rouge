// Dev mode's extra Vite plugin for the canvas (loaded by @rouge-kit/react's dev worker through
// its `plugins` option): the module `virtual:canvas-entries`, rebuilt when an entry file appears
// or disappears under the folders the canvas shows, so new files show up without a restart.
import { entriesModule, ENTRY_FILE, isInside } from "./discover.mjs";
import { resolve } from "node:path";
import { controlPlugin } from "./control/plugin.mjs";

export const VIRTUAL = "virtual:canvas-entries";
const RESOLVED = "\0" + VIRTUAL;

export function canvasEntries({ folders }) {
  const roots = folders.map((f) => resolve(f));
  return {
    name: "canvas-entries",
    enforce: "pre",
    resolveId(id) {
      return id === VIRTUAL ? RESOLVED : null;
    },
    load(id) {
      return id === RESOLVED ? entriesModule(roots) : null;
    },
    configureServer(server) {
      const changed = (file) => {
        if (!ENTRY_FILE.test(file) || !roots.some((r) => isInside(file, r))) return;
        for (const env of Object.values(server.environments ?? {})) {
          const mod = env.moduleGraph?.getModuleById?.(RESOLVED);
          if (!mod) continue;
          env.moduleGraph.invalidateModule(mod);
          if (typeof env.reloadModule === "function") env.reloadModule(mod);
          else env.hot.send({ type: "update", updates: [{ type: "js-update", path: mod.url, acceptedPath: mod.url, timestamp: Date.now() }] });
        }
      };
      server.watcher.on("add", changed);
      server.watcher.on("unlink", changed);
    },
  };
}

/** The dev worker calls this with its workerData. */
export default function plugins(workerData) {
  return [canvasEntries({ folders: workerData.canvasFolders ?? [] }), controlPlugin(workerData)];
}
