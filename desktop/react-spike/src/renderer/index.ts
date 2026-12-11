// A React renderer whose host tree is a Blitz DOM living in Rust on the UI thread.
// Host components are HTML elements (div, span, button, input, ...) styled with CSS, so
// components read like React DOM code. Each React commit becomes one batch of ops.
import Reconciler from "react-reconciler";
import {
  ConcurrentRoot,
  DefaultEventPriority,
  DiscreteEventPriority,
  ContinuousEventPriority,
  NoEventPriority,
} from "react-reconciler/constants.js";
import { createContext, type ReactNode } from "react";
import { loadNative, type NativeUi } from "./native.ts";

type Props = Record<string, any>;
type Op = (string | number | boolean)[];

export class HostNode {
  parent: HostNode | null = null;
  /** Last value the native side reported for a text input (to avoid echoing it back). */
  nativeValue: string | undefined;
  constructor(
    public id: number,
    public type: string,
    public props: Props,
  ) {}
  focus() {
    queueOp(["focus", this.id]);
    flushOps();
  }
}
export class HostText {
  parent: HostNode | null = null;
  constructor(
    public id: number,
    public text: string,
  ) {}
}
type Instance = HostNode | HostText;
interface Container {
  id: 0;
  children: Instance[];
}

// ---------------------------------------------------------------------------------------
// Op batching

let native: NativeUi;
let ops: Op[] = [];
let seq = 0;
let nextId = 1;
const nodes = new Map<number, Instance>();

function queueOp(op: Op) {
  ops.push(op);
}
function flushOps() {
  if (ops.length === 0) return;
  seq += 1;
  const batch = JSON.stringify({ seq, ops });
  if (process.env.REACT_BLITZ_DEBUG) console.error(`[commit ${seq}] ${ops.length} ops`);
  ops = [];
  native.apply(batch);
  for (const cb of commitListeners) cb(seq);
}
const commitListeners = new Set<(seq: number) => void>();
const frameListeners = new Set<(f: FrameInfo) => void>();
export interface FrameInfo {
  frame: number;
  seq: number;
  paintMs: number;
  at: number;
}
/** Called with the batch sequence number after each commit is sent to the UI thread. */
export function onCommit(cb: (seq: number) => void) {
  commitListeners.add(cb);
  return () => commitListeners.delete(cb);
}
/** Called after each frame the UI thread paints, with the last batch it contains. */
export function onFrame(cb: (f: FrameInfo) => void) {
  frameListeners.add(cb);
  return () => frameListeners.delete(cb);
}
export function lastSeq() {
  return seq;
}

// ---------------------------------------------------------------------------------------
// Props -> ops

const EVENT_PROPS: Record<string, string> = {
  onClick: "click",
  onDoubleClick: "dblclick",
  onInput: "input",
  onKeyDown: "keydown",
  onKeyUp: "keyup",
  onFocus: "focus",
  onBlur: "blur",
  onScroll: "scroll",
  onPointerDown: "pointerdown",
  onPointerUp: "pointerup",
  onMouseEnter: "mouseenter",
  onMouseLeave: "mouseleave",
};
function eventNameFor(type: string, prop: string): string | undefined {
  // React DOM semantics: onChange on text inputs fires on every edit.
  if (prop === "onChange") return type === "input" || type === "textarea" ? "input" : "change";
  return EVENT_PROPS[prop];
}

const UNITLESS = new Set(["opacity", "zIndex", "flexGrow", "flexShrink", "flex", "fontWeight", "lineHeight", "order", "zoom"]);
function cssName(k: string) {
  return k.startsWith("--") ? k : k.replace(/[A-Z]/g, (c) => "-" + c.toLowerCase());
}
function cssValue(k: string, v: unknown) {
  if (v == null || v === false || v === "") return "";
  if (typeof v === "number" && v !== 0 && !UNITLESS.has(k)) return `${v}px`;
  return String(v);
}

function diffProps(node: HostNode, prev: Props, next: Props) {
  const id = node.id;
  for (const key of Object.keys(prev)) {
    if (key === "children" || key === "key" || key === "ref" || key in next) continue;
    const ev = eventNameFor(node.type, key);
    if (ev) queueOp(["l", id, ev, false]);
    else if (key === "style") for (const s of Object.keys(prev.style ?? {})) queueOp(["s", id, cssName(s), ""]);
    else queueOp(["r", id, key === "className" ? "class" : key]);
  }
  for (const key of Object.keys(next)) {
    if (key === "children" || key === "key" || key === "ref") continue;
    const p = prev[key];
    const n = next[key];
    if (p === n) continue;
    const ev = eventNameFor(node.type, key);
    if (ev) {
      if (!!p !== !!n) queueOp(["l", id, ev, !!n]);
      continue;
    }
    if (key === "style") {
      const ps = (p ?? {}) as Props;
      const ns = (n ?? {}) as Props;
      for (const s of Object.keys(ps)) if (!(s in ns)) queueOp(["s", id, cssName(s), ""]);
      for (const s of Object.keys(ns)) if (ps[s] !== ns[s]) queueOp(["s", id, cssName(s), cssValue(s, ns[s])]);
      continue;
    }
    if (key === "value" || key === "defaultValue") {
      if (key === "defaultValue" && p !== undefined) continue;
      const v = n == null ? "" : String(n);
      // Controlled input: do not echo back what the native editor just told us, or a fast
      // typist would lose keystrokes typed while JS was busy.
      if (v === node.nativeValue) continue;
      node.nativeValue = v;
      queueOp(["a", id, "value", v]);
      continue;
    }
    if (key === "autoFocus") {
      // Blitz focuses an element carrying `autofocus` when it is inserted.
      if (n) queueOp(["a", id, "autofocus", ""]);
      continue;
    }
    const attr = key === "className" ? "class" : key === "htmlFor" ? "for" : key;
    if (n == null || n === false) queueOp(["r", id, attr]);
    else queueOp(["a", id, attr, n === true ? "" : String(n)]);
  }
}

// ---------------------------------------------------------------------------------------
// Events: native posts {type, chain:[target..root]}; we bubble through current props.

let currentUpdatePriority: number = NoEventPriority;
const DISCRETE = new Set(["click", "dblclick", "input", "keydown", "keyup", "focus", "blur", "pointerdown", "pointerup", "change"]);

export interface SyntheticEvent {
  type: string;
  target: { id: number; value?: string; node?: HostNode };
  currentTarget: HostNode | null;
  key?: string;
  scrollTop?: number;
  synthetic: boolean;
  stopPropagation(): void;
  preventDefault(): void;
}

function dispatchNativeEvent(msg: any) {
  const chain: number[] = msg.chain ?? [];
  const target = nodes.get(chain[0]);
  let stopped = false;
  const ev: SyntheticEvent = {
    type: msg.type,
    target: { id: chain[0], value: msg.value, node: target instanceof HostNode ? target : undefined },
    currentTarget: null,
    key: msg.key,
    scrollTop: msg.scrollTop,
    synthetic: !!msg.synthetic,
    stopPropagation() {
      stopped = true;
    },
    preventDefault() {
      // Default actions run on the UI thread before JS sees the event; see README.
    },
  };
  if (msg.type === "input" && target instanceof HostNode) target.nativeValue = msg.value;
  const prev = currentUpdatePriority;
  currentUpdatePriority = DISCRETE.has(msg.type) ? DiscreteEventPriority : ContinuousEventPriority;
  try {
    for (const id of chain) {
      const node = nodes.get(id);
      if (!(node instanceof HostNode)) continue;
      for (const [prop, handler] of Object.entries(node.props)) {
        if (typeof handler !== "function" || eventNameFor(node.type, prop) !== msg.type) continue;
        ev.currentTarget = node;
        handler(ev);
      }
      if (stopped) break;
    }
  } catch (e) {
    console.error(e);
  } finally {
    currentUpdatePriority = prev;
  }
}

// ---------------------------------------------------------------------------------------
// Host config

const hostConfig: any = {
  rendererPackageName: "react-blitz-spike",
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

  createInstance(type: string, props: Props) {
    const node = new HostNode(nextId++, type, {});
    nodes.set(node.id, node);
    queueOp(["c", node.id, type]);
    diffProps(node, {}, props);
    node.props = props;
    return node;
  },
  createTextInstance(text: string) {
    const node = new HostText(nextId++, text);
    nodes.set(node.id, node);
    queueOp(["t", node.id, text]);
    return node;
  },
  appendInitialChild(parent: HostNode, child: Instance) {
    child.parent = parent;
    queueOp(["p", parent.id, child.id]);
  },
  finalizeInitialChildren: () => false,
  commitMount: () => {},
  shouldSetTextContent: () => false,
  getRootHostContext: () => ({}),
  getChildHostContext: (ctx: object) => ctx,
  getPublicInstance: (i: Instance) => i,
  prepareForCommit: () => null,
  resetAfterCommit: () => flushOps(),
  preparePortalMount: () => {},
  clearContainer(container: Container) {
    for (const c of container.children) queueOp(["x", 0, c.id]);
    container.children = [];
  },

  appendChild(parent: HostNode, child: Instance) {
    child.parent = parent;
    queueOp(["p", parent.id, child.id]);
  },
  appendChildToContainer(container: Container, child: Instance) {
    child.parent = null;
    container.children = container.children.filter((c) => c !== child).concat(child);
    queueOp(["p", 0, child.id]);
  },
  insertBefore(parent: HostNode, child: Instance, before: Instance) {
    child.parent = parent;
    queueOp(["i", parent.id, child.id, before.id]);
  },
  insertInContainerBefore(container: Container, child: Instance, before: Instance) {
    container.children = container.children.filter((c) => c !== child);
    container.children.splice(container.children.indexOf(before), 0, child);
    queueOp(["i", 0, child.id, before.id]);
  },
  removeChild(parent: HostNode, child: Instance) {
    forget(child);
    queueOp(["x", parent.id, child.id]);
  },
  removeChildFromContainer(container: Container, child: Instance) {
    container.children = container.children.filter((c) => c !== child);
    forget(child);
    queueOp(["x", 0, child.id]);
  },
  detachDeletedInstance: () => {},
  resetTextContent: () => {},
  commitTextUpdate(node: HostText, _old: string, text: string) {
    node.text = text;
    queueOp(["T", node.id, text]);
  },
  commitUpdate(node: HostNode, _type: string, prev: Props, next: Props) {
    diffProps(node, prev, next);
    node.props = next;
  },
  hideInstance(node: HostNode) {
    queueOp(["s", node.id, "display", "none"]);
  },
  unhideInstance(node: HostNode, props: Props) {
    queueOp(["s", node.id, "display", cssValue("display", props.style?.display)]);
  },
  hideTextInstance(node: HostText) {
    queueOp(["T", node.id, ""]);
  },
  unhideTextInstance(node: HostText, text: string) {
    queueOp(["T", node.id, text]);
  },

  // Priorities (React 19)
  setCurrentUpdatePriority(p: number) {
    currentUpdatePriority = p;
  },
  getCurrentUpdatePriority: () => currentUpdatePriority,
  resolveUpdatePriority: () => (currentUpdatePriority !== NoEventPriority ? currentUpdatePriority : DefaultEventPriority),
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
  bindToConsole: (methodName: string, args: unknown[], badgeName: string) =>
    Function.prototype.bind.call((console as any)[methodName], console, ...args),
};

function forget(node: Instance) {
  nodes.delete(node.id);
  node.parent = null;
  // Descendants are dropped natively; their ids are never reused, so stale map entries are
  // only a small leak. A production renderer would walk the subtree here.
}

const reconciler = (Reconciler as any)(hostConfig);

// ---------------------------------------------------------------------------------------
// Public API

export interface RenderOptions {
  title?: string;
  width?: number;
  height?: number;
  /** Global CSS added once in <head>. */
  css?: string;
}

interface RootState {
  root: unknown;
  container: Container;
}

/** Render into the window. Calling it again (e.g. after a full reload) reuses the window. */
export function render(element: ReactNode, opts: RenderOptions = {}) {
  const g = globalThis as { __reactBlitzRoot?: RootState };
  native = loadNative();
  if (!g.__reactBlitzRoot) {
    const debug = !!process.env.REACT_BLITZ_DEBUG;
    native.start({ title: opts.title, width: opts.width, height: opts.height }, (json) => {
      const msg = JSON.parse(json);
      if (debug && msg.type !== "__frame") console.error("[event]", json);
      if (msg.type === "__frame") {
        for (const cb of frameListeners) cb(msg);
      } else if (msg.type === "__closed") {
        process.exit(0);
      } else {
        dispatchNativeEvent(msg);
      }
    });
    if (opts.css) queueOp(["css", opts.css]);
    reconciler.injectIntoDevTools();
    const container: Container = { id: 0, children: [] };
    const root = reconciler.createContainer(
      container,
      ConcurrentRoot,
      null,
      false,
      null,
      "",
      (e: unknown) => console.error("uncaught", e),
      (e: unknown) => console.error("caught", e),
      (e: unknown) => console.error("recoverable", e),
      null,
    );
    g.__reactBlitzRoot = { root, container };
  }
  reconciler.updateContainer(element, g.__reactBlitzRoot.root, null, null);
}

/** Synchronous calls into the UI thread, for agents and tests. */
export const ui = {
  tree(): unknown {
    return JSON.parse(loadNative().request(JSON.stringify({ op: "tree" })));
  },
  act(id: string, action: string, value?: string): unknown {
    return JSON.parse(loadNative().request(JSON.stringify({ op: "act", id, action, value })));
  },
};
