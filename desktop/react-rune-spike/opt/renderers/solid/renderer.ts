// Solid's universal renderer on the patch protocol: the module babel-preset-solid's output
// imports (generate: "universal", moduleName: "rune-solid-renderer"). Every callback maps onto
// bridge.ts's RNode; batching, props -> wire, stats and events are the bridge's.
import { createRenderer } from "solid-js/universal";
import { RNode } from "../bridge.ts";

export const {
  render: solidRender, effect, memo, createComponent, createElement, createTextNode, insertNode, insert, spread, setProp, mergeProps, use,
} = createRenderer<RNode>({
  createElement: (tag) => new RNode(tag),
  createTextNode: (value) => new RNode("#text", String(value)),
  replaceText: (node, value) => node.setText(String(value)),
  isTextNode: (node) => node.type === "#text",
  setProperty: (node, name, value) => node.setProp(name, value),
  insertNode: (parent, node, anchor) => parent.insertBefore(node, anchor ?? null),
  removeNode: (parent, node) => parent.removeChild(node),
  getParentNode: (node) => node.parentNode ?? undefined,
  getFirstChild: (node) => node.firstChild ?? undefined,
  getNextSibling: (node) => node.nextSibling ?? undefined,
});
