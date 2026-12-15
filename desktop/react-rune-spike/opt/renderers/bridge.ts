// The patch protocol (packages/rune-react/PROTOCOL.md) for renderers that mutate a tree of
// nodes in place (Preact through a DOM-shaped node, Solid's universal renderer), rather than
// committing like React. Shared by opt/renderers/preact and opt/renderers/solid.
//
// - RNode is a small retained tree with DOM-like links (parentNode, firstChild, nextSibling),
//   which both renderers need to walk.
// - One batch per render pass: the first change of a pass schedules a microtask that flushes.
//   At the flush, every node first inserted during the pass is created with its final props
//   (so a node whose props were set one by one still costs one "c" op), then the inserts and
//   removals run in order, then changed props of older nodes are diffed and patched.
// - Raw text inside a <text> is folded into the <text>'s `text` prop, as React's
//   shouldSetTextContent does, so a label change is one "u" op on every renderer.
// - Stats, `notifyOnNextCommit`, the `presented` mechanism and event dispatch keep the shape of
//   packages/rune-react/src/reconciler.ts (props -> wire is copied from there), so the probe and
//   the benchmark driver work unchanged.
import { loadHost, log, useSyncConsole, type NativeHost } from "rune-react/platform";

export type Props = Record<string, any>;
type Op = unknown[];

const KINDS = new Set(["view", "text", "input", "scroll", "vlist"]);

let host: NativeHost;
let ops: Op[] = [];
let creates: RNode[] = [];
const dirty = new Set<RNode>();
const detached = new Set<RNode>(); // removed during this pass; deleted at its end unless re-inserted
let seq = 0;
let nextId = 1;
let notifyNext = false;
let scheduled = false;
let passStart = 0;
const nodes = new Map<number, RNode>();

export const stats = { commitPhaseMs: 0, lastCommitPhaseMs: 0, commits: 0, ops: 0, bytes: 0, bridgeMs: 0, lastOps: 0, lastBytes: 0, lastBridgeMs: 0, events: 0, handlerMs: 0, lastHandlerMs: 0 };
const presentedWaiters = new Map<number, (ms: number) => void>();
const commitListeners = new Set<(seq: number) => void>();

/** Called on every change: the first one of a pass schedules the flush. */
function touch() {
  if (scheduled) return;
  scheduled = true;
  passStart = performance.now();
  (globalThis as any).__rrMark?.("commit-start");
  queueMicrotask(flush);
}

export class RNode {
  id = 0;
  props: Props = {};
  wire: Props = {};
  queued = false; // "c" sent or pending
  isNew = false; // first inserted during the current pass
  deleted = false; // deleted on the host
  lastParent = 0;
  nativeValue: string | undefined;
  seq = 0;
  parentNode: RNode | null = null;
  firstChild: RNode | null = null;
  lastChild: RNode | null = null;
  nextSibling: RNode | null = null;
  previousSibling: RNode | null = null;
  constructor(public type: string, public text = "") {
    if (type !== "#text" && type !== "#root" && !KINDS.has(type)) throw new Error(`<${type}> is not a Rune element (use view, text, input, scroll or vlist)`);
    this.id = type === "#root" ? 0 : nextId++;
    this.queued = type === "#root";
  }
  /** Raw text inside a <text> is not a host node: it becomes the parent's `text` prop. */
  get folded() { return this.type === "#text" && this.parentNode?.type === "text"; }

  setProps(p: Props) { this.props = p; this.changed(); }
  setProp(name: string, value: unknown) {
    if (value === undefined) delete this.props[name];
    else this.props[name] = value;
    this.changed();
  }
  setText(t: string) {
    if (t === this.text) return;
    this.text = t;
    if (this.folded) this.parentNode!.changed();
    else this.changed();
  }
  changed() {
    if (!this.queued || this.isNew) return touch(); // a pending create reads the final props
    dirty.add(this);
    touch();
  }
  queue() {
    if (this.queued) return;
    this.queued = this.isNew = true;
    nodes.set(this.id, this);
    creates.push(this);
    touch();
  }
  insertBefore(child: RNode, before: RNode | null) {
    if (child.parentNode) child.parentNode.removeChild(child);
    child.parentNode = this;
    child.nextSibling = before;
    child.previousSibling = before ? before.previousSibling : this.lastChild;
    if (child.previousSibling) child.previousSibling.nextSibling = child; else this.firstChild = child;
    if (before) before.previousSibling = child; else this.lastChild = child;
    if (child.folded) return this.changed();
    this.queue();
    if (child.deleted) resurrect(child);
    else { detached.delete(child); child.queue(); }
    ops.push(["a", this.id, child.id, before ? before.id : 0]);
  }
  appendChild(child: RNode) { this.insertBefore(child, null); }
  /** Detaches now; the host deletes it at the end of the pass unless it was inserted again (a
   *  move: Solid's array reconciliation removes a node and re-inserts it, as the DOM allows). */
  removeChild(child: RNode) {
    this.unlink(child);
    if (this.type === "text" && child.type === "#text") return this.changed();
    if (!child.queued) return;
    child.lastParent = this.id;
    detached.add(child);
    touch();
  }
  remove() { this.parentNode?.removeChild(this); }
  private unlink(c: RNode) {
    if (c.previousSibling) c.previousSibling.nextSibling = c.nextSibling; else this.firstChild = c.nextSibling;
    if (c.nextSibling) c.nextSibling.previousSibling = c.previousSibling; else this.lastChild = c.previousSibling;
    c.parentNode = c.nextSibling = c.previousSibling = null;
  }
  foldedText() {
    let s = "";
    for (let c = this.firstChild; c; c = c.nextSibling) if (c.type === "#text") s += c.text;
    return s;
  }
}

function forget(n: RNode) {
  nodes.delete(n.id);
  dirty.delete(n);
  n.deleted = true;
  n.queued = false;
  for (let c = n.firstChild; c; c = c.nextSibling) forget(c);
}

/** A subtree deleted on the host in an earlier pass is inserted again: create it anew (new ids). */
function resurrect(n: RNode) {
  n.id = nextId++;
  n.deleted = false;
  n.queue();
  for (let c = n.firstChild; c; c = c.nextSibling) {
    if (c.folded) continue;
    resurrect(c);
    ops.push(["a", n.id, c.id, 0]);
  }
}

export const root = new RNode("#root");

// ------------------------------------------------------------------ props -> wire (from reconciler.ts)

const EV: [string, number][] = [
  ["onPress", 1], ["onChangeText", 2], ["onChange", 2], ["onSubmit", 4], ["onFocus", 8], ["onBlur", 8],
  ["onHoverChange", 16], ["onHoverIn", 16], ["onHoverOut", 16], ["onScroll", 32], ["onDoublePress", 64],
];

function toWire(n: RNode): Props {
  const p = n.props, type = n.type;
  const w: Props = {};
  let ev = 0;
  for (const [k, bit] of EV) if (typeof p[k] === "function") ev |= bit;
  if (ev) w.ev = ev;
  if (p.tw) w.tw = p.tw;
  if (p.style) w.style = p.style;
  const id = p.testID ?? p.id;
  if (id != null) w.id = String(id);
  if (p.role) w.role = p.role;
  const label = p["aria-label"] ?? p.accessibilityLabel;
  if (label != null) w.label = String(label);
  const checked = p["aria-checked"] ?? p.checked;
  if (checked != null) w.checked = !!checked;
  if (p.disabled || p["aria-disabled"]) w.disabled = true;
  if (p.focusable != null) w.focusable = !!p.focusable;
  if (type === "text") w.text = n.foldedText();
  if (type === "input") {
    if (p.placeholder != null) w.placeholder = String(p.placeholder);
    if (p.secure) w.secure = true;
    if (p.multiline) w.multiline = true;
    if (p.autoFocus) w.autofocus = true;
  }
  for (const k of ["spring", "matched", "count", "estimate", "index", "bind", "drag", "measure"]) if (p[k] != null) w[k] = p[k];
  if (p.layout) w.layout = true;
  if (p.horizontal) w.horizontal = true;
  if (p.scrollValue) w.scroll_value = p.scrollValue;
  return w;
}

function same(a: unknown, b: unknown) {
  if (a === b) return true;
  if (typeof a !== "object" || typeof b !== "object" || !a || !b) return false;
  return JSON.stringify(a) === JSON.stringify(b);
}

function diffWire(prev: Props, next: Props): Props | null {
  let patch: Props | null = null;
  for (const k in prev) if (!(k in next)) (patch ??= {})[k] = null;
  for (const k in next) if (!same(prev[k], next[k])) (patch ??= {})[k] = next[k];
  return patch;
}

function syncInput(node: RNode, value: unknown) {
  if (value === undefined) return;
  const v = value == null ? "" : String(value);
  if (v === node.nativeValue) return;
  node.nativeValue = v;
  ops.push(["v", node.id, v, node.seq]);
}

// ------------------------------------------------------------------ the flush

/** Ask for a `presented` callback for the next commit (for measurements). */
export function notifyOnNextCommit(): Promise<{ seq: number; ms: number }> {
  notifyNext = true;
  return new Promise((resolve) => {
    const off = (s: number) => {
      commitListeners.delete(off);
      presentedWaiters.set(s, (ms) => resolve({ seq: s, ms }));
    };
    commitListeners.add(off);
  });
}

export function flush() {
  if (!scheduled) return; // already flushed by hand
  scheduled = false;
  const out: Op[] = [];
  for (const n of creates) {
    if (n.type === "#text") { out.push(["c", n.id, "raw", { text: n.text }]); n.isNew = false; continue; }
    n.wire = toWire(n);
    out.push(["c", n.id, n.type, n.wire]);
    if (n.type === "input") {
      n.nativeValue = n.props.value ?? n.props.defaultValue ?? "";
      if (n.nativeValue) out.push(["v", n.id, n.nativeValue, 0]);
    }
    n.isNew = false;
  }
  creates = [];
  const structural = ops;
  ops = out;
  for (const o of structural) ops.push(o);
  for (const n of detached) {
    if (n.parentNode) continue; // inserted again
    ops.push(["d", n.lastParent, n.id]);
    forget(n);
  }
  detached.clear();
  for (const n of dirty) {
    if (n.type === "#text") { ops.push(["t", n.id, n.text]); continue; }
    const w = toWire(n);
    const patch = diffWire(n.wire, w);
    n.wire = w;
    if (patch) ops.push(["u", n.id, patch]);
    if (n.type === "input") syncInput(n, n.props.value);
  }
  dirty.clear();
  send();
  (globalThis as any).__rrMark?.("commit-end");
  const dt = performance.now() - passStart;
  stats.commitPhaseMs += dt;
  stats.lastCommitPhaseMs = dt;
}

function send() {
  if (ops.length === 0) return;
  seq++;
  const t0 = performance.now();
  const batch = JSON.stringify({ seq, notify: notifyNext, ops });
  notifyNext = false;
  host.apply(batch);
  const dt = performance.now() - t0;
  stats.commits++;
  stats.ops += ops.length;
  stats.bytes += batch.length;
  stats.bridgeMs += dt;
  stats.lastOps = ops.length;
  stats.lastBytes = batch.length;
  stats.lastBridgeMs = dt;
  if (process.env.RUNE_REACT_DEBUG) log(`[commit ${seq}] ${ops.length} ops, ${batch.length} bytes`);
  ops = [];
  for (const cb of [...commitListeners]) cb(seq);
}

// ------------------------------------------------------------------ events (as in reconciler.ts)

const pendingInputs = new Set<RNode>();

function dispatch(json: string) {
  const m = JSON.parse(json);
  if (m.t === "presented") {
    presentedWaiters.get(m.seq)?.(m.ms);
    presentedWaiters.delete(m.seq);
    return;
  }
  if (m.t === "closed") process.exit(0);
  if (m.t === "error") return log("[rune] host error:", m.message);
  const node = nodes.get(m.id);
  if (!node) return;
  const p = node.props;
  const t0 = performance.now();
  try {
    switch (m.t) {
      case "press": p.onPress?.({ type: "press", target: node }); break;
      case "dpress": p.onDoublePress?.({ type: "dpress", target: node }); break;
      case "input":
        node.nativeValue = m.v;
        node.seq = m.seq;
        p.onChangeText?.(m.v);
        p.onChange?.({ type: "change", target: { value: m.v }, nativeEvent: { text: m.v } });
        if (p.value !== undefined) {
          pendingInputs.add(node);
          setTimeout(() => {
            for (const n of pendingInputs) syncInput(n, n.props.value);
            pendingInputs.clear();
            send();
          }, 0);
        }
        break;
      case "submit": p.onSubmit?.(m.v); p.onSubmitEditing?.({ nativeEvent: { text: m.v } }); break;
      case "focus": (m.on ? p.onFocus : p.onBlur)?.({ type: m.on ? "focus" : "blur", target: node }); break;
      case "hover": p.onHoverChange?.(m.on); (m.on ? p.onHoverIn : p.onHoverOut)?.(); break;
      case "scroll": p.onScroll?.({ x: m.x, y: m.y }); break;
      case "range": p.onRange?.(m.first, m.last); break;
    }
  } catch (e) {
    log("[rune] handler error", (e as Error)?.stack ?? e);
  } finally {
    const dt = performance.now() - t0;
    stats.events++;
    stats.handlerMs += dt;
    stats.lastHandlerMs = dt;
  }
}

// ------------------------------------------------------------------ start-up and the rest of rune-react's API

/** Connects to the window once (from the JavaScript thread) and reports the first frame. */
export function connect() {
  const g = globalThis as any;
  host = loadHost();
  if (g.__runeBridgeConnected) return;
  g.__runeBridgeConnected = true;
  useSyncConsole();
  host.connect(dispatch);
  g.__rrMark?.("connected");
  const launched = Number(process.env.RR_LAUNCHED_AT ?? 0);
  notifyOnNextCommit().then(({ ms }) => {
    const cpu = process.cpuUsage();
    log(JSON.stringify({ event: "first-frame", ms: Math.round(ms), sinceLaunchMs: launched ? Math.round(ms - launched) : null, processCpuMs: Math.round((cpu.user + cpu.system) / 1000) }));
  });
}

export function request<T = unknown>(req: object): T {
  return JSON.parse(loadHost().request(JSON.stringify(req)));
}

export const native = {
  stats: () => request<Record<string, number>>({ op: "stats" }),
  rect: (n: RNode) => request<[number, number, number, number] | null>({ op: "rect", id: n.id }),
  scroll: (n: RNode) => request<[number, number] | null>({ op: "scroll", id: n.id }),
  value: (name: string) => request<number | null>({ op: "value", name }),
  focus: (n: RNode) => { ops.push(["f", n.id]); send(); },
  scrollTo: (n: RNode, x: number, y: number) => { ops.push(["s", n.id, x, y]); send(); },
};

export { log };
