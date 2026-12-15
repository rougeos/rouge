// rune-react's API (packages/rune-react/src/index.ts) on Preact. The build aliases `react` and
// `react-dom` to preact/compat and `rune-react` to this module, so the proof's app runs unchanged.
//
// Preact has no reconciler package: it renders into DOM nodes. It gets a fake `document` whose
// nodes are bridge.ts's RNode (createElementNS, createTextNode, insertBefore, remove, data,
// nextSibling ...). Props do not go through Preact's DOM property code at all: a vnode hook
// (options.vnode, public API) moves a host element's props into one object, `__p`, which the node
// takes whole, the way React's commitUpdate does; so `style` objects, handlers that take a string
// (onChangeText) and two numbers (onRange) reach the bridge as they are.
import "preact/compat"; // first: its options.vnode hook must run after ours
import { options, render as preactRender, type VNode } from "preact";
import { RNode, root, connect, flush } from "../bridge.ts";

export { stats, native, request, notifyOnNextCommit, RNode as HostNode } from "../bridge.ts";
export { VirtualList } from "../../../packages/rune-react/src/VirtualList.tsx";
export { log, runtimeName, heapBytes } from "rune-react/platform";
export type { Binding, Role, CompiledStyle } from "../../../packages/rune-react/src/elements.ts";

const doc = {
  createElementNS: (_ns: unknown, type: string) => new RNode(type),
  createElement: (type: string) => new RNode(type),
  createTextNode: (text: unknown) => new RNode("#text", String(text)),
};
(globalThis as any).document ??= doc;

// The DOM surface Preact touches, on RNode.
Object.defineProperties(RNode.prototype, {
  ownerDocument: { value: doc },
  nodeType: { get() { return this.type === "#text" ? 3 : 1; } },
  localName: { get() { return this.type; } },
  data: { get() { return this.text; }, set(v) { this.setText(String(v)); } },
  __p: { get() { return this.props; }, set(v) { this.setProps(v); } },
  childNodes: { get() { const a = []; for (let c = this.firstChild; c; c = c.nextSibling) a.push(c); return a; } },
});

const prevVnode = options.vnode;
options.vnode = (vnode: VNode<any>) => {
  if (typeof vnode.type === "string") {
    const { children, ref, key, ...p } = vnode.props as any;
    vnode.props = ref === undefined ? { __p: p, children } : { __p: p, children, ref };
  }
  prevVnode?.(vnode);
};
// Effects after the frame: without requestAnimationFrame Preact waits 35 ms; run them next turn.
(options as any).requestAnimationFrame = (cb: () => void) => setTimeout(cb, 0);

/** Render into the Rune window (from the JavaScript thread). */
export function render(element: any) {
  connect();
  preactRender(element, root as any);
  flush();
}
