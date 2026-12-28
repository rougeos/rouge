import { after } from "node:test";

// Let Kit draw the row and tile icons without loading the native module in Node.
// Give each drawing its own pixel handle, just as the host does.
let next = 0;
export function drawOwnSvg() {
  return { id: ++next, release() {} };
}

export function installIconHost() {
  const previous = globalThis.__kitHost;
  globalThis.__kitHost = { drawOwnSvg };
  after(() => { globalThis.__kitHost = previous; });
}
