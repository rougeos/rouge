// The module kit-canvas generates from the folders it shows (packages/canvas/node/discover.mjs).
declare module "virtual:canvas-entries" {
  import type { EntryFile } from "./entries.ts";
  export const roots: string[];
  export const files: EntryFile[];
}

declare module "@rouge-kit/canvas/node/discover" {
  export function matchesOnly(pattern: string | undefined, e: { id: string; group: string; title: string }): boolean;
}

// `import text from "./file?raw"`: a file's text, from Vite in dev mode and from the snapshot
// bundler's `rawText` plugin (packages/canvas/node/snapshot.mjs). The code examples use it.
declare module "*?raw" {
  const text: string;
  export default text;
}
