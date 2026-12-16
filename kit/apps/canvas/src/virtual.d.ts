// The module kit-canvas generates from the folders it shows (packages/canvas/node/discover.mjs).
declare module "virtual:canvas-entries" {
  import type { EntryFile } from "./entries.ts";
  export const roots: string[];
  export const files: EntryFile[];
}

declare module "@rouge-kit/canvas/node/discover" {
  export function matchesOnly(pattern: string | undefined, e: { id: string; group: string; title: string }): boolean;
}
