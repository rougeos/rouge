// Loads the Rust addon (Node-API). The same .node file loads under Node, Bun and Deno.
import { createRequire } from "node:module";
import { existsSync } from "node:fs";
import { fileURLToPath } from "node:url";

export interface NativeUi {
  start(opts: { title?: string; width?: number; height?: number }, onEvent: (json: string) => void): void;
  apply(batch: string): void;
  request(json: string): string;
}

function candidates(): string[] {
  const list: string[] = [];
  if (process.env.REACT_BLITZ_ADDON) list.push(process.env.REACT_BLITZ_ADDON);
  for (const rel of ["./react_blitz.node", "../../native/react_blitz.node", "../native/react_blitz.node"]) {
    try {
      list.push(fileURLToPath(new URL(rel, import.meta.url)));
    } catch {
      /* import.meta.url may be unusual under some loaders */
    }
  }
  list.push(`${process.cwd()}/native/react_blitz.node`, `${process.cwd()}/dist/react_blitz.node`);
  return list;
}

export function loadNative(): NativeUi {
  const g = globalThis as { __reactBlitzNative?: NativeUi };
  if (g.__reactBlitzNative) return g.__reactBlitzNative;
  // Embedded QuickJS-ng host (qjs-host): the same Rust core, reached through host functions.
  const host = (globalThis as any).__host;
  if (host) {
    g.__reactBlitzNative = {
      start(opts, onEvent) {
        (globalThis as any).__onEvent = onEvent;
        host.start(opts.title ?? "", opts.width ?? 480, opts.height ?? 640);
      },
      apply: (b) => host.apply(b),
      request: (j) => host.request(j),
    };
    return g.__reactBlitzNative;
  }
  const path = candidates().find((p) => existsSync(p));
  if (!path) throw new Error("react_blitz.node not found; run `npm run build:native`");
  const require = createRequire(import.meta.url);
  g.__reactBlitzNative = require(path) as NativeUi;
  return g.__reactBlitzNative;
}
