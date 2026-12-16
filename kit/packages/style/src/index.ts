// Styled components: Tiwi's API on our elements.
//
//   const Card = tiwi.view`
//     p-4 rounded-xl bg-surface-1
//     ${{ isUrgent: "bg-danger", size: { small: "p-2", large: "p-6" }, $defaultVariants: { size: "small" } }}
//   `;
//   const BigCard = tiwi(Card)`p-8`;
//   <Card $isUrgent $size="large" className="mt-2" />
//
// The component logic is Tiwi's own (vendor/tiwi, a public library under MIT, with the change in
// vendor/tiwi-core-entry.patch). Two things differ from Tiwi's web entry:
//
// - The element factory: on our elements the merged value goes to `tw` (the compiled style), not
//   `className`.
// - The merge: class strings never reach the app. The build step (src/tiwi-transform.mjs)
//   replaces each class string of a styled template (the base text and each variant value) with a
//   token and registers the compiled style object for it. The merge looks the tokens up and merges
//   the objects property by property, in declaration order, so the later declaration wins with no
//   class-merging library. The inline `className` arrives already compiled and is merged last.
import { jsx } from "react/jsx-runtime";
import type { ComponentType } from "react";
import type { HostNode, Intrinsics } from "@rouge-kit/react";
import { twm } from "./runtime.mjs";
import { buildTiwiBase } from "../vendor/tiwi/tiwi.ts";
import type { TiwiBuilder, TiwiFunction } from "../vendor/tiwi/types.ts";

export type { TiwiVariantDefinition, VariantPropsOf, VariantsOf } from "../vendor/tiwi/types.ts";

const TOKEN = 0; // a compiled token starts with U+0000, which no class name contains
const registry = new Map<string, object>();
const warned = new Set<string>();
const DEV = typeof process !== "undefined" && process.env.NODE_ENV !== "production";

/** Called by compiled modules: token -> compiled style object. */
export function __tiwiReg(table: Record<string, object>): void {
  for (const k in table) registry.set(k, table[k]!);
}

/** Tiwi's merge step over compiled styles: base and variant parts in order, then className. */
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
          console.warn(`[style] unknown style token ${JSON.stringify(s)}: was the module compiled?`);
        }
      } else objs.push(s); // not compiled (a definition only known at run time): table lookup
    } else objs.push(p);
  }
  return twm(...objs);
}

type Props = Record<string, any> | null | undefined;

/** Our elements take the compiled style as `tw`; components keep `className`. */
function createElement(type: ComponentType, props: Props) {
  if (typeof type === "string" && props && "className" in props) {
    const { className, ...rest } = props;
    return jsx(type, className === undefined ? rest : { ...rest, tw: className });
  }
  return jsx(type, props);
}

/** The elements styled components can be built on. */
export type StyledElement = "view" | "text" | "input" | "scroll" | "icon";
export type ElementBuilders = { [K in StyledElement]: TiwiBuilder<Intrinsics[K], HostNode> };
export interface KitTiwi extends TiwiFunction, ElementBuilders {}

const base = buildTiwiBase(createElement, mergeStyles);
const any = base as any;
export const tiwi: KitTiwi = Object.assign(base, {
  view: any("view"),
  text: any("text"),
  input: any("input"),
  scroll: any("scroll"),
  icon: any("icon"),
}) as KitTiwi;
export default tiwi;
