// The run-time half of the style compiler: merging the constant style objects the compiler hoisted.
// `twm(a, cond && b, c)` is what `cn("...", cond && "...", "...")` compiles to. Results are
// cached by the identity of their parts, so the same combination is the same object and React's
// prop diff sends nothing.

const ids = new WeakMap();
let nextId = 1;
const merged = new Map();
const table = new Map();
const warned = new Set();
const DEV = typeof process !== "undefined" && process.env.NODE_ENV !== "production";

// The nested parts of a style object (resolve.mjs, NESTED; kept here so the run time does not
// load the resolver).
const NESTED = new Set(["hover", "press", "group_press", "adjacent_press", "group_focus_visible", "focus", "focus_visible", "open", "checked", "selected", "highlighted", "invalid", "disabled", "dark", "inactive", "translucent", "sm", "md", "lg", "xl", "xxl"]);

function mergeInto(dst, src) {
  for (const k in src) {
    const v = src[k];
    if (NESTED.has(k) && dst[k] && typeof v === "object") dst[k] = mergeInto({ ...dst[k] }, v);
    else dst[k] = v;
  }
  return dst;
}

function idOf(o) {
  let id = ids.get(o);
  if (!id) ids.set(o, (id = nextId++));
  return id;
}

/** Registers the single-class table of a module (for class strings only known at run time). */
export function twreg(t) {
  for (const k in t) table.set(k, t[k]);
}

/** Run-time fallback for a string the compiler could not see: looked up class by class. */
function fromString(s) {
  const key = "s:" + s;
  let o = merged.get(key);
  if (o) return o;
  o = {};
  for (const c of s.split(/\s+/)) {
    if (!c) continue;
    const t = table.get(c);
    if (t) mergeInto(o, t);
    else if (DEV && !warned.has(c)) {
      warned.add(c);
      console.warn(`[style] class "${c}" was only known at run time and is not in any compiled module; it has no effect`);
    }
  }
  merged.set(key, o);
  return o;
}

export function twm(...parts) {
  const objs = [];
  for (const p of parts) {
    if (!p) continue;
    if (typeof p === "string") objs.push(fromString(p));
    else if (Array.isArray(p)) { const m = twm(...p); if (m) objs.push(m); }
    else objs.push(p);
  }
  if (objs.length === 0) return undefined;
  if (objs.length === 1) return objs[0];
  const key = objs.map(idOf).join(",");
  let o = merged.get(key);
  if (!o) {
    o = {};
    for (const x of objs) mergeInto(o, x);
    merged.set(key, o);
  }
  return o;
}

/** `tw\`px-4 py-2\`` outside JSX: compiled away; this only runs if the compiler missed it. */
export function tw(strings, ...vals) {
  return fromString(String.raw({ raw: strings }, ...vals));
}
