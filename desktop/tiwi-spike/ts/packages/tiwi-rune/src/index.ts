// Tiwi's API on our React layer: `tiwi.view`...``, `tiwi(Base)`...``, variants as `$` props.
//
// The component logic is Tiwi's own (vendor/tiwi, MIT, github.com/baqhub/tiwi, with the small
// "core entry" change in vendor/tiwi-core-entry.patch). Two things differ from Tiwi's web entry:
//
// - The element factory: on our intrinsic elements the merged value goes to `tw` (compiled
//   style), not `className`.
// - The merge: class strings never reach the app. The build step (src/transform.mjs) replaces each
//   class string of a styled template (base text and each variant string) with a token and
//   registers the compiled style object for that token. The merge looks the tokens up and merges
//   the style objects property by property, in declaration order, so "later declaration wins"
//   holds without a class-merging library. The inline `className` arrives already compiled (the
//   layer's existing transform) and is merged last.
import {jsx} from "react/jsx-runtime";
import type {ComponentType} from "react";
import {twm} from "tailwind-rune/runtime";
import {buildTiwiBase} from "../vendor/tiwi/tiwi.ts";
import type {TiwiBuilder, TiwiFunction} from "../vendor/tiwi/types.ts";
import type {HostNode} from "rune-react";
import type {Intrinsics} from "../../rune-react/src/elements.ts";

export type {
  TiwiVariantDefinition,
  VariantPropsOf,
  VariantsOf,
} from "../vendor/tiwi/types.ts";

const TOKEN = 0; // a compiled token starts with U+0000, which no class name can contain
const registry = new Map<string, object>();
const warned = new Set<string>();
const DEV = typeof process !== "undefined" && process.env.NODE_ENV !== "production";

/** Called by compiled modules: token -> compiled style object. */
export function __tiwiReg(table: Record<string, object>): void {
  for (const k in table) registry.set(k, table[k]!);
}

/** Tiwi's merge step, over compiled styles: base and variant parts in order, then className. */
export function mergeStyles(parts: ReadonlyArray<unknown>): object | undefined {
  const objs: unknown[] = [];
  for (const p of parts) {
    if (!p) continue;
    if (typeof p === "string") {
      const s = p.trim();
      if (!s) continue;
      if (s.charCodeAt(0) === TOKEN) {
        const o = registry.get(s);
        if (o) objs.push(o);
        else if (DEV && !warned.has(s)) {
          warned.add(s);
          console.warn(`[tiwi-rune] unknown style token ${JSON.stringify(s)}: module not compiled?`);
        }
      } else objs.push(s); // not compiled (a definition only known at run time): table lookup
    } else objs.push(p);
  }
  return twm(...objs);
}

type Props = Record<string, any> | null | undefined;

/** Host elements take the compiled style as `tw`; components keep `className`. */
function createElement(type: ComponentType, props: Props) {
  if (typeof type === "string" && props && "className" in props) {
    const {className, ...rest} = props;
    return jsx(type, className === undefined ? rest : {...rest, tw: className});
  }
  return jsx(type, props);
}

export type IntrinsicBuilders = {
  [K in "view" | "text" | "input" | "scroll"]: TiwiBuilder<Intrinsics[K], HostNode>;
};
export interface RuneTiwi extends TiwiFunction, IntrinsicBuilders {}

const base = buildTiwiBase(createElement, mergeStyles);
const any = base as any;
export const tiwi: RuneTiwi = Object.assign(base, {
  view: any("view"),
  text: any("text"),
  input: any("input"),
  scroll: any("scroll"),
}) as RuneTiwi;
export const tw = tiwi;
export default tiwi;
