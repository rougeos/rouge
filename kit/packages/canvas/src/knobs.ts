// An entry's own knobs: values an entry reads and a tool (or, later, the canvas's controls) can
// change while it is shown, to look at a prop's every value without editing the file.
//
//   export const Label = entry("Label", () => {
//     const k = useKnobs({ text: "Save", disabled: false, size: knob("regular", ["small", "regular", "large"]) });
//     return <Button label={k.text} disabled={k.disabled} size={k.size} />;
//   });
//
// The canvas shows them as a row of controls under its toolbar, and `kit-canvas knobs
// text="Save as…" disabled=true` sets them too; they go back to their defaults when another entry
// is opened.
import { useEffect, useId, useSyncExternalStore } from "react";

export interface Knob<T> {
  readonly kind: "knob";
  value: T;
  options?: readonly T[];
}

/** A knob with a fixed list of values. */
export function knob<T>(value: T, options?: readonly T[]): Knob<T> {
  return { kind: "knob", value, options };
}

type Plain<D> = { [K in keyof D]: D[K] extends Knob<infer T> ? T : D[K] };

/** What an entry says of one knob: its default, and its values when the list is fixed. */
export interface KnobSpec {
  readonly value: unknown;
  readonly options?: readonly unknown[];
}

interface Store {
  /** The knobs of everything now shown that reads some. */
  schema: Record<string, KnobSpec>;
  /** Each `useKnobs`'s own part of `schema`. */
  mounted: Map<string, Record<string, KnobSpec>>;
  schemaVersion: number;
  /** The entry the values were set on. */
  entry: string | undefined;
  values: Record<string, unknown>;
  listeners: Set<() => void>;
  version: number;
}

/** Shared with the canvas (apps/canvas/src/control.ts), across module reloads. */
export function knobStore(): Store {
  const g = globalThis as any;
  const s = (g.__kitCanvasKnobs ??= { schema: {}, values: {}, listeners: new Set(), version: 0 });
  s.mounted ??= new Map();
  s.schemaVersion ??= 0;
  return s;
}

const tell = () => {
  for (const f of knobStore().listeners) f();
};

export function setKnobs(values: Record<string, unknown>, replace = false) {
  const s = knobStore();
  s.values = replace ? { ...values } : { ...s.values, ...values };
  s.version++;
  tell();
}

/** The values belong to the entry they were set on: the canvas says which one it is about to show,
 *  while rendering it, so that its first frame has its own defaults. */
export function knobsBelongTo(entry: string | undefined) {
  const s = knobStore();
  if (entry === undefined || s.entry === entry) return;
  if (s.entry !== undefined && Object.keys(s.values).length) {
    s.values = {};
    s.version++;
  }
  s.entry = entry;
}

const subscribe = (f: () => void) => {
  const s = knobStore();
  s.listeners.add(f);
  return () => s.listeners.delete(f);
};

function publish() {
  const s = knobStore();
  s.schema = Object.assign({}, ...s.mounted.values());
  s.schemaVersion++;
  tell();
}

/** The knobs of what is shown and the values set on them, for the canvas's controls. */
export function useKnobList() {
  useSyncExternalStore(subscribe, () => `${knobStore().version}:${knobStore().schemaVersion}`);
  const { schema, values } = knobStore();
  return { schema, values };
}

export function useKnobs<D extends Record<string, unknown>>(defaults: D): Plain<D> {
  useSyncExternalStore(subscribe, () => knobStore().version);
  const s = knobStore();
  const out: Record<string, unknown> = {};
  const schema: Record<string, KnobSpec> = {};
  for (const [k, d] of Object.entries(defaults)) {
    const isKnob = !!d && typeof d === "object" && (d as Knob<unknown>).kind === "knob";
    const def = isKnob ? (d as Knob<unknown>).value : d;
    schema[k] = { value: def, options: isKnob ? (d as Knob<unknown>).options : undefined };
    out[k] = k in s.values ? s.values[k] : def;
  }
  const id = useId();
  const signature = JSON.stringify(schema);
  useEffect(() => {
    knobStore().mounted.set(id, schema);
    publish();
    return () => {
      knobStore().mounted.delete(id);
      publish();
    };
  }, [id, signature]);
  return out as Plain<D>;
}
