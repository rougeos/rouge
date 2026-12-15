// rune-react's API for the Solid port (the build aliases `rune-react` here, so opt/app/probe.ts
// runs unchanged): render plus the bridge's stats, notify and native reads.
import type { JSX } from "solid-js";
import { solidRender } from "./renderer.ts";
import { root, connect, flush } from "../bridge.ts";

export { stats, native, request, notifyOnNextCommit, RNode as HostNode } from "../bridge.ts";
export { log, runtimeName, heapBytes } from "rune-react/platform";

/** Render into the Rune window (from the JavaScript thread). Returns the dispose function. */
export function render(code: () => JSX.Element) {
  connect();
  const dispose = solidRender(code as any, root);
  flush();
  return dispose;
}
