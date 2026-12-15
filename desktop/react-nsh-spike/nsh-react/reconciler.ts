// React on Native Shell: a react-reconciler host config whose host tree is Native Shell's own
// renderer, driven through the functions its compiled JSX calls (`nsh:rt`). Two things `nsh:rt`
// 0.9.0 has no function for are built from what it has:
//   - removing a node: the node is moved into a detached view made for the commit, which is then
//     dropped, so Native Shell's garbage collection releases both (`trash`);
//   - changing a text: either a new text node replaces the old one (three ops), or (`textMode`
//     "signal") a <text> whose children are plain text shows them through a native signal and a
//     reactive insert, which Native Shell updates in place (one SetText) but which ties the text
//     to Native Shell's reactive ownership (README: as it is, it keeps removed nodes alive).
// With nsh-rt-remove-settext.patch applied, `nsh:rt` has `remove` and `setText`, used instead.
import Reconciler from "react-reconciler";
import { ConcurrentRoot, DefaultEventPriority, DiscreteEventPriority, NoEventPriority } from "react-reconciler/constants.js";
import { createContext, type ReactNode } from "react";
import * as rt from "nsh:rt";
import type { NshNode } from "nsh:rt";
import { effect, mount, signal, type Signal } from "nsh";

// A namespace import: importing a name the runtime lacks would fail to link.
const { element, text: textNode, prop, insert, list } = rt;
const rtRemove = (rt as any).remove as ((parent: NshNode, child: NshNode) => void) | undefined;
const rtSetText = (rt as any).setText as ((node: NshNode, value: string) => void) | undefined;

type Props = Record<string, any>;

/** How a <text>'s plain-text children change (README, "Text"). */
export const config = {
  textMode: (rtSetText ? "patched" : process.env.NSH_REACT_TEXT === "signal" ? "signal" : "replace") as "replace" | "signal" | "patched",
};

type TextContent = { value: string; node: NshNode | null; sig: Signal<string> | null };

export class Instance {
  /** The text of a <text> whose children are plain text. */
  text: TextContent | null = null;
  /** The data of an <nshlist> (Native Shell's virtualised list reads it). */
  list: Signal<unknown[]> | null = null;
  /** The props of an <nsh component>, as the native signals its getters read. */
  island: Map<string, Signal<unknown>> | null = null;
  /** Event props this node has a native listener for (the listener reads `props`). */
  listening = new Set<string>();
  constructor(public node: NshNode, public type: string, public props: Props) {}
}
export class TextInstance {
  parent: NshNode | null = null;
  constructor(public node: NshNode, public value: string) {}
}
type Child = Instance | TextInstance;

// ------------------------------------------------------------------ stats (for measurements)

export const stats = { commits: 0, calls: 0, lastCalls: 0, commitMs: 0, lastCommitMs: 0, created: 0, removed: 0 };
let commitStart = 0;
let callsAtStart = 0;

// ------------------------------------------------------------------ removal

// A removed node is moved into this detached view; the view is dropped after the commit and
// Native Shell's collector releases it and what it holds (dom.rs: "a node nothing refers to any
// more is collected and its native view released").
let bin: NshNode | null = null;
function trash(parent: NshNode, node: NshNode) {
  stats.calls++;
  stats.removed++;
  if (rtRemove) return rtRemove(parent, node);
  bin ??= (stats.calls++, element("view"));
  insert(bin, node);
}

// ------------------------------------------------------------------ props

let currentPriority: number = NoEventPriority;
let reconciler: any;

const isEvent = (k: string) => k.length > 2 && k[0] === "o" && k[1] === "n" && k.charCodeAt(2) < 91;

/** Runs an event handler at discrete priority, then renders what it changed. */
function dispatch(f: () => void) {
  const prev = currentPriority;
  currentPriority = DiscreteEventPriority;
  try {
    f();
  } finally {
    currentPriority = prev;
  }
  // Discrete updates render synchronously, in this engine turn, so their ops leave with the
  // event's own commit (as React DOM flushes discrete events).
  reconciler.flushSyncWork();
}

/** One native listener per event prop and node, calling whatever handler React last committed. */
function listener(inst: Instance, name: string) {
  return (e: unknown) => dispatch(() => inst.props[name]?.(e));
}

function setProp(inst: Instance, key: string, value: unknown) {
  if (key === "children" || key === "key" || key === "ref") return;
  if (key === "className") key = "class";
  if (isEvent(key)) {
    const has = typeof value === "function";
    if (has === inst.listening.has(key)) return; // the listener reads the new handler from props
    if (has) inst.listening.add(key);
    else inst.listening.delete(key);
    stats.calls++;
    prop(inst.node, key, has ? listener(inst, key) : undefined);
    return;
  }
  stats.calls++;
  prop(inst.node, key, value);
}

function shallowEqual(a: any, b: any) {
  if (a === b) return true;
  if (!a || !b || typeof a !== "object" || typeof b !== "object") return false;
  const ka = Object.keys(a);
  if (ka.length !== Object.keys(b).length) return false;
  for (const k of ka) if (a[k] !== b[k]) return false;
  return true;
}

const textOf = (c: unknown): string =>
  Array.isArray(c) ? c.map(textOf).join("") : c == null || c === false || c === true ? "" : String(c);
const isTextContent = (c: unknown): boolean =>
  typeof c === "string" || typeof c === "number" ||
  (Array.isArray(c) && c.every((x) => x == null || typeof x === "string" || typeof x === "number" || typeof x === "boolean"));

// ------------------------------------------------------------------ host config

// ------------------------------------------------------------------ Native Shell's virtualised list

// <nshlist data renderItem keyExtractor estimatedItemSize class>: Native Shell's own recycling
// list (`nsh:rt`'s `list`, list.rs). The core decides which rows exist; each cell is a React root
// of its own, re-rendered when the core hands the cell another item (the cell's item accessor is
// a native signal, followed with an `effect`).
function createList(props: Props): Instance {
  const data = signal<unknown[]>(props.data ?? []);
  const inst = new Instance(null as unknown as NshNode, "nshlist", props);
  const node = list({
    get each() { return data(); },
    keyExtractor: props.keyExtractor,
    estimatedItemSize: props.estimatedItemSize ?? 28,
    class: props.class ?? props.className,
    testID: props.testID,
    children: (item: () => unknown, index: () => number) => {
      const cell = element("view");
      const root = reconciler.createContainer(cell, 0 /* LegacyRoot: synchronous */, null, false, null, "",
        (e: any) => console.error(e?.stack ?? e), () => {}, () => {}, null);
      const draw = (it: unknown, i: number) => {
        reconciler.updateContainerSync(inst.props.renderItem(it, i), root, null, null);
        reconciler.flushSyncWork();
      };
      // First drawn here, under the cell's own reactive owner (list.rs gives each cell a root),
      // so what the rows make natively goes with the cell.
      draw(item(), index());
      let first = true;
      effect(() => {
        const it = item();
        const i = index();
        if (first) return void (first = false);
        // Not drawn inside the effect: what the render makes (the reactive text of a <text>)
        // would belong to this effect and be disposed when it runs again. Nor inside the parent's
        // React commit (the data changes in commitUpdate), where React defers a nested root.
        queueMicrotask(() => draw(it, i));
      });
      return cell;
    },
  });
  inst.node = node;
  inst.list = data;
  return inst;
}

// ------------------------------------------------------------------ Native Shell components

// <nsh component={Switch} checked={on} onChange={...} />: any Native Shell component (its Rust
// base components, nsh's own TSX components) inside the React tree. Its props are getters over
// native signals, which commitUpdate sets; events call React's latest handler. It is called the
// way compiled JSX calls a component (`nsh:rt`'s `component`). Children are not passed (yet).
function createComponent(props: Props): Instance {
  const inst = new Instance(null as unknown as NshNode, "nsh", props);
  const sigs = new Map<string, Signal<unknown>>();
  const p: Record<string, unknown> = {};
  for (const k in props) {
    if (k === "component" || k === "children" || k === "key" || k === "ref") continue;
    if (isEvent(k)) {
      p[k] = (...args: unknown[]) => dispatch(() => inst.props[k]?.(...args));
      continue;
    }
    const s = signal(props[k]);
    sigs.set(k, s);
    Object.defineProperty(p, k === "className" ? "class" : k, { get: () => s(), enumerable: true });
  }
  let out = rt.component(props.component, p) as unknown;
  if (typeof out !== "object" || out === null || Array.isArray(out)) {
    // Not a single node: shown in a view of its own.
    const holder = element("view");
    insert(holder, out);
    out = holder;
  }
  inst.node = out as NshNode;
  inst.island = sigs;
  return inst;
}

function create(type: string, props: Props): Instance {
  if (type === "nshlist") return createList(props);
  if (type === "nsh") return createComponent(props);
  stats.calls++;
  stats.created++;
  const inst = new Instance(element(type), type, props);
  for (const k in props) setProp(inst, k, props[k]);
  if (type === "text" && isTextContent(props.children)) {
    const value = textOf(props.children);
    stats.calls += 2;
    if (config.textMode === "signal") {
      const sig = signal(value);
      inst.text = { value, node: null, sig };
      insert(inst.node, () => sig());
    } else {
      const node = textNode(value);
      inst.text = { value, node, sig: null };
      insert(inst.node, node);
    }
  }
  return inst;
}

function setText(inst: Instance, value: string) {
  const t = inst.text!;
  if (t.value === value) return;
  t.value = value;
  if (t.sig) return t.sig.set(value);
  if (rtSetText) {
    stats.calls++;
    return rtSetText(t.node!, value);
  }
  const fresh = textNode(value);
  stats.calls += 2;
  insert(inst.node, fresh, t.node!);
  trash(inst.node, t.node!);
  t.node = fresh;
}

function place(parent: NshNode, child: Child, before?: Child) {
  stats.calls++;
  if (child instanceof TextInstance) child.parent = parent;
  insert(parent, child.node, before?.node);
}

const hostConfig: any = {
  rendererPackageName: "nsh-react",
  rendererVersion: "0.0.0",
  extraDevToolsConfig: null,
  supportsMutation: true,
  supportsPersistence: false,
  supportsHydration: false,
  supportsMicrotasks: true,
  scheduleMicrotask: queueMicrotask,
  scheduleTimeout: setTimeout,
  cancelTimeout: clearTimeout,
  noTimeout: -1,
  isPrimaryRenderer: true,
  warnsIfNotActing: false,

  createInstance: (type: string, props: Props) => create(type, props),
  createTextInstance(value: string) {
    stats.calls++;
    return new TextInstance(textNode(value), value);
  },
  appendInitialChild: (parent: Instance, child: Child) => place(parent.node, child),
  finalizeInitialChildren: () => false,
  commitMount: () => {},
  shouldSetTextContent: (type: string, props: Props) => type === "text" && isTextContent(props.children),
  getRootHostContext: () => ({}),
  getChildHostContext: (ctx: object) => ctx,
  getPublicInstance: (i: Child) => i.node,
  prepareForCommit() {
    commitStart = performance.now();
    callsAtStart = stats.calls;
    return null;
  },
  resetAfterCommit() {
    bin = null; // dropped: collected with what was removed this commit
    const dt = performance.now() - commitStart;
    stats.commits++;
    stats.lastCommitMs = dt;
    stats.commitMs += dt;
    stats.lastCalls = stats.calls - callsAtStart;
  },
  preparePortalMount: () => {},
  clearContainer: () => {},
  appendChild: (parent: Instance, child: Child) => place(parent.node, child),
  appendChildToContainer: (root: NshNode, child: Child) => place(root, child),
  insertBefore: (parent: Instance, child: Child, before: Child) => place(parent.node, child, before),
  insertInContainerBefore: (root: NshNode, child: Child, before: Child) => place(root, child, before),
  removeChild: (parent: Instance, child: Child) => trash(parent.node, child.node),
  removeChildFromContainer: (root: NshNode, child: Child) => trash(root, child.node),
  detachDeletedInstance(inst: Child) {
    if (inst instanceof Instance) inst.props = {}; // its listeners now call nothing
  },
  resetTextContent(inst: Instance) {
    if (inst.text) setText(inst, "");
  },
  commitTextUpdate(inst: TextInstance, _old: string, value: string) {
    // A raw text node (text mixed with elements inside a <text>). Without `setText` it is
    // replaced: three ops instead of one SetText.
    inst.value = value;
    if (rtSetText) {
      stats.calls++;
      return rtSetText(inst.node, value);
    }
    if (!inst.parent) return;
    const fresh = textNode(value);
    stats.calls += 2;
    insert(inst.parent, fresh, inst.node);
    trash(inst.parent, inst.node);
    inst.node = fresh;
  },
  commitUpdate(inst: Instance, type: string, prev: Props, next: Props) {
    inst.props = next;
    if (inst.list) {
      if (next.data !== prev.data) inst.list.set(next.data ?? []);
      return;
    }
    if (inst.island) {
      for (const [k, s] of inst.island) if (next[k] !== prev[k]) s.set(next[k]);
      return;
    }
    for (const k in prev) if (!(k in next)) setProp(inst, k, undefined);
    for (const k in next) {
      if (k === "children") continue;
      const v = next[k];
      if (v === prev[k] || (k === "style" && shallowEqual(v, prev[k]))) continue;
      setProp(inst, k, v);
    }
    if (inst.text && type === "text" && isTextContent(next.children)) setText(inst, textOf(next.children));
  },
  hideInstance(inst: Instance) {
    stats.calls++;
    prop(inst.node, "style", { ...(inst.props.style ?? {}), display: "none" });
  },
  unhideInstance(inst: Instance, props: Props) {
    stats.calls++;
    prop(inst.node, "style", props.style ?? {});
  },
  hideTextInstance: () => {},
  unhideTextInstance: () => {},
  setCurrentUpdatePriority: (p: number) => { currentPriority = p; },
  getCurrentUpdatePriority: () => currentPriority,
  resolveUpdatePriority: () => (currentPriority !== NoEventPriority ? currentPriority : DefaultEventPriority),
  resolveEventType: () => null,
  resolveEventTimeStamp: () => -1.1,
  shouldAttemptEagerTransition: () => false,
  trackSchedulerEvent: () => {},
  requestPostPaintCallback: () => {},
  getInstanceFromNode: () => null,
  beforeActiveInstanceBlur: () => {},
  afterActiveInstanceBlur: () => {},
  prepareScopeUpdate: () => {},
  getInstanceFromScope: () => null,
  maySuspendCommit: () => false,
  maySuspendCommitOnUpdate: () => false,
  maySuspendCommitInSyncRender: () => false,
  preloadInstance: () => true,
  startSuspendingCommit: () => {},
  suspendInstance: () => {},
  waitForCommitToBeReady: () => null,
  getSuspendedCommitReason: () => null,
  NotPendingTransition: null,
  HostTransitionContext: createContext(null),
  resetFormInstance: () => {},
  bindToConsole: (m: string, args: unknown[]) => Function.prototype.bind.call((console as any)[m], console, ...args),
};

reconciler = (Reconciler as any)(hostConfig);

/**
 * Mounts `app` as the Native Shell app: Native Shell's `mount` gets a root <view>, and React renders
 * into it synchronously, so the first frame already holds React's tree.
 */
export function render(app: ReactNode, rootClass = "flex-1") {
  mount(() => {
    const root = element("view");
    prop(root, "class", rootClass);
    const container = reconciler.createContainer(root, ConcurrentRoot, null, false, null, "",
      (e: any) => console.error("uncaught", e?.stack ?? e), (e: any) => console.error("caught", e?.stack ?? e),
      (e: any) => console.error("recoverable", e), null);
    reconciler.updateContainerSync(app, container, null, null);
    reconciler.flushSyncWork();
    return root;
  });
}

export { reconciler };
