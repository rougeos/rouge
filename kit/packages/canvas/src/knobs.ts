// An entry's own knobs: values an entry reads and a tool (or, later, the canvas's controls) can
// change while it is shown, to look at a prop's every value without editing the file.
//
//   export const Label = entry("Label", () => {
//     const k = useKnobs({ text: "Save", disabled: false, size: knob("regular", ["small", "regular", "large"]) });
//     return <Button label={k.text} disabled={k.disabled} size={k.size} />;
//   });
//
// `kit-canvas knobs text="Save as…" disabled=true` sets them; they go back to their defaults when
// another entry is opened.
import { useSyncExternalStore } from "react";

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

interface Store {
  schema: Record<string, { value: unknown; options?: readonly unknown[] }>;
  values: Record<string, unknown>;
  listeners: Set<() => void>;
  version: number;
}

/** Shared with the canvas (apps/canvas/src/control.ts), across module reloads. */
export function knobStore(): Store {
  const g = globalThis as any;
  return (g.__kitCanvasKnobs ??= { schema: {}, values: {}, listeners: new Set(), version: 0 });
}

export function setKnobs(values: Record<string, unknown>, replace = false) {
  const s = knobStore();
  s.values = replace ? { ...values } : { ...s.values, ...values };
  s.version++;
  for (const f of s.listeners) f();
}

const subscribe = (f: () => void) => {
  const s = knobStore();
  s.listeners.add(f);
  return () => s.listeners.delete(f);
};

export function useKnobs<D extends Record<string, unknown>>(defaults: D): Plain<D> {
  useSyncExternalStore(subscribe, () => knobStore().version);
  const s = knobStore();
  const out: Record<string, unknown> = {};
  const schema: Store["schema"] = {};
  for (const [k, d] of Object.entries(defaults)) {
    const isKnob = !!d && typeof d === "object" && (d as Knob<unknown>).kind === "knob";
    const def = isKnob ? (d as Knob<unknown>).value : d;
    schema[k] = { value: def, options: isKnob ? (d as Knob<unknown>).options : undefined };
    out[k] = k in s.values ? s.values[k] : def;
  }
  s.schema = schema;
  return out as Plain<D>;
}
