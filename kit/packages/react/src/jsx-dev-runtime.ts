// Dev mode's JSX function: React's own, plus where each element was written. The JSX transform
// passes the source position in development; for our elements it travels to the core as the
// `src` prop (docs/protocol.md), so review tools can go from an element to the line that made it
// (kit/apps/canvas/AGENTS.md). For a component, the position of its use is passed down as
// `__kitUse`, which reaches the element it renders when it forwards its props (styled
// components do). Production builds use jsx-runtime.ts and carry none of this.
import { jsxDEV as reactJsxDEVBuild, Fragment } from "react/jsx-dev-runtime";
import { jsx as reactJsxProd } from "react/jsx-runtime";
// Throwaway (T075 (c)): with React's production build (KIT_REACT_PROD) there is no jsxDEV.
const reactJsxDEV: any = reactJsxDEVBuild ?? ((type: any, props: any, key: any) => (reactJsxProd as any)(type, props, key));

export { Fragment };
export type { JSX } from "./jsx-runtime.ts";

type Source = { fileName?: string; lineNumber?: number; columnNumber?: number } | undefined;

// One array per place, so memoised components see the same prop on every render.
const places = new Map<string, unknown[]>();

function place(s: Source, name: string | null): unknown[] | null {
  if (!s?.fileName) return null;
  const k = `${s.fileName}:${s.lineNumber}:${s.columnNumber}:${name ?? ""}`;
  let p = places.get(k);
  if (!p) {
    // Relative to the workspace when a review tool says where it is (control/server.mjs): the
    // path travels with every element, so it is kept short.
    const root: string | undefined = (globalThis as any).__kitSourceRoot;
    const file = root && s.fileName.startsWith(root) ? s.fileName.slice(root.length) : s.fileName;
    places.set(k, (p = name ? [file, s.lineNumber ?? 0, s.columnNumber ?? 0, name] : [file, s.lineNumber ?? 0, s.columnNumber ?? 0]));
  }
  return p;
}

/** A component (function, forwardRef or memo); not a fragment, context or other built-in. */
function isComponent(t: any): boolean {
  return typeof t === "function" || (!!t && typeof t === "object" && ("render" in t || "type" in t));
}

const NO_SRC = !!(globalThis as any).process?.env?.KIT_NO_SRC; // throwaway (T075 (c)): measure without positions

export function jsxDEV(type: any, props: any, key: any, isStatic: boolean, source: Source, self: unknown) {
  if (NO_SRC) return (reactJsxDEV as any)(type, props, key, isStatic, source, self);
  if (props && typeof props === "object" && source) {
    if (typeof type === "string") {
      const p = place(source, null);
      if (p) props = { ...props, __kitSrc: p };
    } else if (isComponent(type)) {
      const p = place(source, type.displayName ?? type.name ?? type.render?.name ?? null);
      if (p) props = { ...props, __kitUse: p };
    }
  }
  return (reactJsxDEV as any)(type, props, key, isStatic, source, self);
}
