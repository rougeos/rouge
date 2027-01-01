// Row templates (docs/lists.md): a row written once in TSX, turned into a template the core
// instantiates for any record while drawing, with no JavaScript at scroll time.
//
// The row function runs once, at the list's first render, with a record whose fields are
// placeholders. What it returns is walked: our elements become template nodes; a field used as
// text, an id, a label or a checked state becomes a binding; a styled component given a field as
// a variant is evaluated once per value the field can take, and the styles that differ become a
// choice by that field; `when(field, <El/>)` shows an element only for records where the field
// is truthy. Handlers stay in JavaScript: a press, a held press, a secondary press or a named action
// reports the record's key, and the handler runs with the same record object reading the real
// record's fields.
//
// What a template cannot express is an error at that first render, naming the element and why:
// state or effects in a component of the row, a field inside a computed style, an event other than
// a press, a held press or a secondary press, a component whose structure depends on a field. Such a
// row is written as an ordinary React row instead (docs/lists.md, "escape hatch").
import * as React from "react";
import { isValidElement, type ReactElement, type ReactNode } from "react";
import type { AccessibleAction } from "./elements.ts";

const EXPR = Symbol("kit.expr");

/** An expression of the template's wire form (crates/core/src/template.rs). */
export type Expr = Record<string, unknown> | string | number | boolean | null;

/** A placeholder for a field of the record, or a value computed from fields. */
export interface FieldRef {
  readonly [EXPR]: Expr;
  /** The values this field can take, for choosing a variant by it. */
  // Typed loosely where the result goes to a component's variant prop, whose type it cannot know.
  is(...values: (string | number | boolean)[]): any;
  /** Formatted: `bytes`, `date`, `time`, `datetime`, `number`, `relative`. */
  format(kind: "bytes" | "date" | "time" | "datetime" | "number" | "relative"): string & FieldRef;
  /** Maps the field's values to others (texts or variant names). */
  map<V extends string | number | boolean>(cases: Record<string, V>, otherwise?: V): any;
  eq(value: string | number | boolean | null): boolean & FieldRef;
  not(): boolean & FieldRef;
  /** A nested field. */
  [field: string]: any;
}

/** A field of the record as the row function sees it: usable as its value (text, a variant),
 * with the methods above. */
export type Field<V> = V & FieldRef;
/** The record as the row function sees it. */
export type Fields<T> = { readonly [K in keyof T]-?: Field<T[K]> };

interface Meta {
  expr: Expr;
  /** Values the expression can take, when known (for variants). */
  values?: (string | number | boolean)[];
}

const metas = new WeakMap<object, Meta>();
// Fields turned into text with a template string (`${r.name}`) are registered here and found
// again by their sentinel.
let textRefs: Meta[] = [];
const SENT = /\u0001(\d+)\u0002/g;

function ref(meta: Meta): FieldRef {
  const target = function () {} as unknown as object;
  const p: any = new Proxy(target, {
    get(_t, k) {
      if (k === EXPR) return meta.expr;
      if (k === Symbol.toPrimitive || k === "toString" || k === "valueOf") {
        return () => {
          textRefs.push(meta);
          return `\u0001${textRefs.length - 1}\u0002`;
        };
      }
      if (typeof k === "symbol" || k === "then" || k === "$$typeof") return undefined;
      switch (k) {
        case "is": return (...values: (string | number | boolean)[]) => ref({ expr: meta.expr, values });
        case "format": return (kind: string) => ref({ expr: { fmt: kind, of: meta.expr } });
        case "map": return (cases: Record<string, unknown>, otherwise?: unknown) => ref({
          expr: { case: meta.expr, cases: Object.fromEntries(Object.entries(cases).map(([a, b]) => [a, { lit: b }])), ...(otherwise !== undefined ? { else: { lit: otherwise } } : {}) },
          values: [...new Set([...Object.values(cases), ...(otherwise !== undefined ? [otherwise] : [])])] as (string | number | boolean)[],
        });
        case "eq": return (v: unknown) => ref({ expr: { eq: [meta.expr, { lit: v }] }, values: [true, false] });
        case "not": return () => ref({ expr: { not: meta.expr }, values: [true, false] });
      }
      const e = meta.expr as any;
      if (e && typeof e === "object" && typeof e.f === "string") return ref({ expr: { f: `${e.f}.${String(k)}` } });
      throw new TemplateError(`a computed value has no field ${String(k)}`);
    },
  });
  metas.set(p, meta);
  return p;
}

export function isRef(v: unknown): v is FieldRef {
  return (typeof v === "function" || typeof v === "object") && v !== null && metas.has(v as object);
}

function metaOf(v: unknown): Meta | undefined {
  return isRef(v) ? metas.get(v as object) : undefined;
}

export class TemplateError extends Error {}

/** Plural text: `#` in the forms is replaced by the number. */
export function plural(n: FieldRef | number, forms: { one: string; other: string }): string & FieldRef {
  const e = metaOf(n)?.expr ?? { lit: n as number };
  return ref({ expr: { plural: e, one: forms.one, other: forms.other } }) as string & FieldRef;
}

const WHEN = Symbol.for("kit.template.when");
const ESCAPE = Symbol.for("kit.template.escape");

/** Shows `el` only for records where `cond` is truthy; one inside another, where both are. Outside a
 *  template, an ordinary condition. */
export function when(cond: unknown, el: ReactElement | null): ReactElement | null {
  if (isRef(cond)) return { $$typeof: Symbol.for("react.transitional.element"), type: WHEN, key: null, props: { cond, el } } as any;
  return cond ? el : null;
}

// ------------------------------------------------------------------ the record

let current: Record<string, unknown> | undefined;

/** The record a row function receives: placeholders while the template is made, the real
 *  record's fields while one of its handlers runs. */
export function recordProxy<T>(): T {
  const fields = new Map<string, FieldRef>();
  return new Proxy({}, {
    get(_t, k) {
      if (typeof k === "symbol") return undefined;
      if (current) return current[k];
      let f = fields.get(k);
      if (!f) fields.set(k, (f = ref({ expr: { f: k }, values: undefined })));
      return f;
    },
  }) as T;
}

/** Runs `fn` with the record proxy reading `rec`. */
export function withRecord<R>(rec: Record<string, unknown>, fn: () => R): R {
  const prev = current;
  current = rec;
  try {
    return fn();
  } finally {
    current = prev;
  }
}

// ------------------------------------------------------------------ walking the row

export interface TNodeWire {
  kind: "view" | "text" | "icon" | "image";
  props: Record<string, unknown>;
  /** By prop. `actionsDisabled` holds one for each named action, `null` where it depends on nothing. */
  bind?: Record<string, Expr | (Expr | null)[]>;
  styles?: { by: Expr; cases: Record<string, unknown> }[];
  on?: { press?: number; longPress?: number; context?: number; actions?: number[] };
  children?: TNodeWire[];
}

export interface Captured {
  root: TNodeWire;
  /** The handlers of presses, held presses and named actions, by action number. */
  handlers: ((...a: unknown[]) => unknown)[];
}

type ToWire = (type: string, props: Record<string, any>) => Record<string, any>;

/** Text children as one expression: literal text, or a join of texts and fields. */
function textExpr(children: unknown): Expr {
  const parts: Expr[] = [];
  const add = (c: unknown) => {
    if (c == null || c === false || c === true) return;
    if (Array.isArray(c)) return c.forEach(add);
    const m = metaOf(c);
    if (m) return parts.push(m.expr);
    if (isValidElement(c)) throw new TemplateError("a <text> in a template holds text and fields, not elements");
    const s = String(c);
    let last = 0;
    for (const x of s.matchAll(SENT)) {
      if (x.index! > last) parts.push(s.slice(last, x.index));
      parts.push(textRefs[Number(x[1])]!.expr);
      last = x.index! + x[0].length;
    }
    if (last < s.length) parts.push(s.slice(last));
  };
  add(children);
  if (parts.every((p) => typeof p === "string")) return parts.join("");
  return parts.length === 1 && typeof parts[0] === "object" ? parts[0] : { cat: parts };
}

function describe(el: any): string {
  const t = el?.type;
  return typeof t === "string" ? `<${t}>` : `<${t?.displayName ?? t?.name ?? "component"}>`;
}

/** Equal as JSON is (a key whose value is undefined counts as absent), without writing either out:
 *  a row's variants are compared field by field, many times per template (T075). */
function same(a: unknown, b: unknown): boolean {
  if (a === b) return true;
  if (typeof a !== "object" || typeof b !== "object" || a === null || b === null) return false;
  if (Array.isArray(a) || Array.isArray(b)) {
    if (!Array.isArray(a) || !Array.isArray(b) || a.length !== b.length) return false;
    for (let i = 0; i < a.length; i++) if (!same(a[i] ?? null, b[i] ?? null)) return false;
    return true;
  }
  const x = a as Record<string, unknown>, y = b as Record<string, unknown>;
  let n = 0;
  for (const k in x) {
    if (x[k] === undefined) continue;
    n++;
    if (!same(x[k], y[k])) return false;
  }
  for (const k in y) if (y[k] !== undefined) n--;
  return n === 0;
}

// What the walk makes is never changed afterwards (a change makes a new node), so a part met
// again is reused: the children a styled component passes through are the same elements for
// every value of its variant, and are walked once instead of once per value, at every level.
class Walker {
  handlers: ((...a: unknown[]) => unknown)[] = [];
  private walked = new Map<object, TNodeWire | null>();
  private toWire: ToWire;
  constructor(toWire: ToWire) {
    this.toWire = toWire;
  }

  node(el: unknown): TNodeWire | null {
    if (el == null || el === false || el === true) return null;
    if (typeof el !== "object") return this.walk(el);
    if (this.walked.has(el)) return this.walked.get(el)!;
    const n = this.walk(el);
    this.walked.set(el, n);
    return n;
  }

  private walk(el: unknown): TNodeWire | null {
    if (Array.isArray(el)) {
      const xs = el.map((x) => this.node(x)).filter(Boolean) as TNodeWire[];
      if (xs.length !== 1) throw new TemplateError("a row is one element (wrap several in a <view>)");
      return xs[0]!;
    }
    if (!isValidElement(el)) throw new TemplateError(`text outside a <text> in a template: ${String(el)}`);
    const e = el as ReactElement<any>;
    const t: any = e.type;
    if (t === WHEN) {
      const n = this.node(e.props.el);
      if (!n) return null;
      const cond = metaOf(e.props.cond)!.expr;
      const own = n.bind?.shown as Expr | undefined;
      return { ...n, bind: { ...n.bind, shown: own === undefined ? cond : { case: { not: cond }, cases: { false: own }, else: { lit: false } } } };
    }
    if (t === ESCAPE) throw new TemplateError("escape() marks a whole row, not part of one");
    if (typeof t === "string") return this.host(t, e.props);
    if (t?.$$typeof === Symbol.for("react.memo")) return this.node({ ...e, type: t.type } as any);
    if (t?.$$typeof === Symbol.for("react.forward_ref")) return this.component((p: any) => t.render(p, null), e.props, describe(e));
    if (typeof t === "function") {
      if (t.prototype?.isReactComponent) throw new TemplateError(`${describe(e)}: class components cannot be part of a template`);
      return this.component(t, e.props, describe(e));
    }
    if (t === Symbol.for("react.fragment")) return this.node(e.props.children);
    throw new TemplateError(`${describe(e)} cannot be part of a template`);
  }

  call(fn: (p: any) => unknown, props: any, name: string): unknown {
    try {
      return fn(props);
    } catch (err) {
      if (err instanceof TemplateError) throw err;
      const m = String((err as Error)?.message ?? err);
      throw new TemplateError(`${name} cannot be part of a template (${/hook/i.test(m) ? "it uses hooks" : m})`);
    }
  }

  /** A component: called with the props; a field passed as a variant is evaluated per value. */
  component(fn: (p: any) => unknown, props: any, name: string): TNodeWire | null {
    // A field given to a variant (`$name`), or with its values named (`.is`, `.map`), is
    // evaluated per value; any other field passes through to where the component uses it.
    const varying = Object.entries(props).filter(([k, v]) => isRef(v) && (k.startsWith("$") || metaOf(v)!.values !== undefined) && !["testID", "id", "aria-label", "aria-description", "aria-checked", "checked", "aria-selected", "aria-expanded", "aria-disabled"].includes(k));
    if (varying.length === 0) return this.node(this.call(fn, props, name));
    if (varying.length > 1) throw new TemplateError(`${name}: only one prop may depend on a field (${varying.map(([k]) => k).join(", ")})`);
    const [k, v] = varying[0]!;
    const meta = metaOf(v)!;
    const values = meta.values ?? (k.startsWith("$") ? [true, false] : undefined);
    if (!values) throw new TemplateError(`${name}: the prop ${k} depends on a field; say which values it takes with .is(...) or .map({...})`);
    const outs = values.map((val) => this.node(this.call(fn, { ...props, [k]: val }, name)));
    return merge(outs, values.map(String), meta.expr, name);
  }

  host(type: string, props: any): TNodeWire {
    if (type !== "view" && type !== "text" && type !== "icon" && type !== "image") throw new TemplateError(`<${type}> cannot be part of a template row (views, texts, icons and images only)`);
    const bind: NonNullable<TNodeWire["bind"]> = {};
    const plain: Record<string, any> = {};
    const on: NonNullable<TNodeWire["on"]> = {};
    // The same handler, met again while a component is evaluated per variant, keeps its number.
    const numberOf = (handler: any): number => {
      const n = this.handlers.indexOf(handler);
      return n < 0 ? this.handlers.push(handler) - 1 : n;
    };
    for (let [k, v] of Object.entries(props)) {
      if (k === "children") continue;
      if (typeof v === "function" && !isRef(v)) {
        const event = k === "onPress" ? "press" : k === "onLongPress" ? "longPress" : k === "onContextMenu" ? "context" : undefined;
        if (event) {
          on[event] = numberOf(v);
          continue;
        }
        throw new TemplateError(`<${type}> ${k}: only onPress, onLongPress and onContextMenu are supported in a template row so far`);
      }
      if (k === "accessibleActions" && Array.isArray(v)) {
        on.actions = v.map((a: AccessibleAction) => numberOf(a.onInvoke));
        const off = v.map((a: AccessibleAction) => metaOf(a.isDisabled)?.expr ?? null);
        if (off.some((e) => e !== null)) {
          bind.actionsDisabled = off;
          v = v.map((a: AccessibleAction, i) => (off[i] === null ? a : { ...a, isDisabled: false }));
        }
      }
      if (type === "image" && k === "image") {
        // A file or bytes would be decoded after the row is drawn; a row is whole in its first frame.
        const pixels = metaOf((v as any)?.source?.pixels);
        if (!pixels) throw new TemplateError("an <image> in a template row draws decoded pixels that a field names (source: { pixels: r.picture })");
        bind.pixels = pixels.expr;
        plain[k] = { ...(v as object), source: { pixels: 0 } };
        continue;
      }
      const m = metaOf(v);
      if (m) {
        const target = k === "testID" || k === "id" ? "id" : k === "aria-label" ? "label" : k === "aria-checked" || k === "checked" ? "checked"
          : k === "aria-selected" ? "selected" : k === "aria-expanded" ? "expanded" : k === "aria-disabled" ? "disabled" : k === "aria-description" ? "description" : k === "offer" ? "offer"
          : type === "icon" && (k === "glyph" || k === "filled") ? k : undefined;
        if (!target) throw new TemplateError(`<${type}> ${k} cannot depend on a field (bind text, ids, labels, descriptions, checked, selected, expanded, disabled, offer, an icon's glyph and filled, and variants)`);
        bind[target] = m.expr;
        continue;
      }
      if (typeof v === "string" && SENT.test(v)) {
        SENT.lastIndex = 0;
        const target = k === "testID" || k === "id" ? "id" : k === "aria-label" ? "label" : undefined;
        if (!target) throw new TemplateError(`<${type}> ${k} cannot depend on a field`);
        bind[target] = textExpr(v);
        continue;
      }
      SENT.lastIndex = 0;
      if (v && typeof v === "object" && JSON.stringify(v).includes("\u0001")) throw new TemplateError(`<${type}> ${k}: a field inside a style object cannot be part of a template`);
      plain[k] = v;
    }
    const n: TNodeWire = { kind: type as TNodeWire["kind"], props: this.toWire(type, { ...plain, children: type === "text" ? "" : undefined }) };
    delete n.props.text;
    if (Object.keys(on).length > 0) n.on = on;
    if (type === "text") {
      const te = textExpr(props.children);
      if (typeof te === "string") n.props.text = te;
      else bind.text = te;
    } else if (type !== "icon") {
      const kids: TNodeWire[] = [];
      const add = (c: unknown) => {
        if (Array.isArray(c)) return c.forEach(add);
        const x = this.node(c);
        if (x) kids.push(x);
      };
      add(props.children);
      if (kids.length) n.children = kids;
    }
    if (Object.keys(bind).length) n.bind = bind;
    return n;
  }
}

/** One template from the same component evaluated per value: where only styles differ, a choice. */
function merge(outs: (TNodeWire | null)[], keys: string[], by: Expr, name: string): TNodeWire | null {
  if (outs.every((o) => o === null)) return null;
  if (outs.some((o) => o === null)) {
    // Present for some values only: shown when the value is one of those.
    const shownFor = keys.filter((_, i) => outs[i] !== null);
    const n = merge(outs.filter(Boolean), shownFor, by, name)!;
    return { ...n, bind: { ...n.bind, shown: { case: by, cases: Object.fromEntries(shownFor.map((k) => [k, { lit: true }])), else: { lit: false } } } };
  }
  const xs = outs as TNodeWire[];
  const first = xs[0]!;
  // The same part for every value (walked once): nothing in it depends on the field.
  if (xs.every((x) => x === first)) return first;
  if (!xs.every((x) => x.kind === first.kind && (x.children?.length ?? 0) === (first.children?.length ?? 0) && same(x.bind, first.bind) && same(x.on, first.on))) {
    throw new TemplateError(`${name}: its structure depends on a field; use when() or escape()`);
  }
  const out: TNodeWire = { ...first, props: { ...first.props } };
  const tws = xs.map((x) => x.props.tw ?? {});
  if (!tws.every((t) => same(t, tws[0]))) {
    delete out.props.tw;
    out.styles = [...(first.styles ?? []), { by, cases: Object.fromEntries(keys.map((k, i) => [k, tws[i]])) }];
  }
  const keysOf = new Set(xs.flatMap((x) => Object.keys(x.props)));
  for (const k of keysOf) {
    if (k === "tw" || xs.every((x) => same(x.props[k], first.props[k]))) continue;
    // An icon's glyph or fill chosen by the variant: bound to the field, one value per case.
    if (first.kind === "icon" && (k === "glyph" || k === "filled") && !first.bind?.[k]) {
      delete out.props[k];
      out.bind = { ...out.bind, [k]: { case: by, cases: Object.fromEntries(keys.map((key, i) => [key, { lit: xs[i]!.props[k] ?? null }])), else: { lit: null } } };
      continue;
    }
    throw new TemplateError(`${name}: ${k} depends on a field in a way a template cannot express`);
  }
  if (first.children) out.children = first.children.map((_, i) => merge(xs.map((x) => x.children![i]!), keys, by, name)!);
  return out;
}

/** Makes the template of a row function. Throws a TemplateError naming what cannot be expressed. */
export function capture<T>(row: (r: T) => ReactNode, toWire: ToWire): Captured {
  textRefs = [];
  const w = new Walker(toWire);
  // The walk calls the row's components itself, inside the list's own render: their hooks must
  // not become the list's. Pure hooks (memo, callback, context, ref) are answered on the spot;
  // a hook with state or effects means the component cannot be a template.
  const internals = (React as any).__CLIENT_INTERNALS_DO_NOT_USE_OR_WARN_USERS_THEY_CANNOT_UPGRADE;
  const saved = internals?.H;
  if (internals) internals.H = pureHooks;
  try {
    const out = row(recordProxy<T>());
    const root = w.node(out);
    if (!root) throw new TemplateError("the row function returned nothing");
    return { root, handlers: w.handlers };
  } finally {
    if (internals) internals.H = saved;
    textRefs = [];
  }
}

const impure = (name: string) => () => {
  throw new TemplateError(`it uses ${name}, which a template row cannot (state and effects need an ordinary row)`);
};
// A stand-in for React's hook dispatcher while a template is captured.
const pureHooks = new Proxy(
  {
    useMemo: (f: () => unknown) => f(),
    useCallback: (f: unknown) => f,
    useContext: (c: any) => c._currentValue,
    use: (c: any) => (c?.$$typeof === Symbol.for("react.context") ? c._currentValue : impure("use(promise)")()),
    useRef: (v: unknown) => ({ current: v }),
    useId: () => "t",
    useDebugValue: () => {},
  } as Record<string, unknown>,
  { get: (t, k: string) => t[k] ?? impure(k) },
);
