// Types for Native Shell's internal renderer module, which only compiled JSX is meant to import
// (crates/nsh-js/src/dom.rs, RT_EXPORTS). Signatures as read from the 0.9.0 source.
declare module "nsh:rt" {
  /** An opaque native node object (`dom.rs` `new_node`). */
  export type NshNode = { readonly __nshNode: unique symbol };
  /** A new host element: view, text, input, scroll, image, ... (`Tag::from_name`). */
  export function element(tag: string): NshNode;
  /** A new raw text node. */
  export function text(value: string): NshNode;
  /** A static child at the end. */
  export function append(parent: NshNode, child: unknown): void;
  /**
   * Children before `marker` (or at the end). A node already in the tree is moved (`insert_before`).
   * A function is a reactive insert: a render effect that reconciles what it returns.
   */
  export function insert(parent: NshNode, value: unknown, marker?: NshNode): void;
  /** Sets a prop once (calling it again sends the new value: `set_prop`). */
  export function prop(node: NshNode, name: string, value: unknown): void;
  /** Calls a component with its props, untracked (what compiled JSX does for `<Component>`). */
  export function component(f: (props: any) => unknown, props: Record<string, unknown>): unknown;
  /** Native Shell's virtualised list (list.rs): `props.children(item, index)` renders a cell. */
  export function list(props: Record<string, unknown>): NshNode;
}

declare module "nsh" {
  export interface Signal<T> {
    (): T;
    set(value: T): void;
    update(f: (v: T) => T): void;
  }
  export function signal<T>(value: T): Signal<T>;
  export function mount(app: () => unknown): void;
  export function effect(f: () => void): void;
}

declare module "nsh/base" {
  export const Switch: (props: any) => unknown;
  export const Input: (props: any) => unknown;
}
