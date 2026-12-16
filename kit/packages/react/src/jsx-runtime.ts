// jsxImportSource target: React's own JSX functions with our intrinsic elements' types.
import type { JSX as ReactJSX } from "react";
import type { Intrinsics, BaseProps } from "./elements.ts";
export { jsx, jsxs, Fragment } from "react/jsx-runtime";

type RJ = ReactJSX.IntrinsicAttributes;
type RCA<T> = ReactJSX.IntrinsicClassAttributes<T>;
type REC = ReactJSX.ElementClass;
type REAP = ReactJSX.ElementAttributesProperty;
type RECA = ReactJSX.ElementChildrenAttribute;

export namespace JSX {
  export type Element = ReactJSX.Element;
  export type ElementType = ReactJSX.ElementType;
  export interface ElementClass extends REC {}
  export interface ElementAttributesProperty extends REAP {}
  export interface ElementChildrenAttribute extends RECA {}
  export type LibraryManagedAttributes<C, P> = ReactJSX.LibraryManagedAttributes<C, P>;
  export interface IntrinsicAttributes extends RJ {}
  export interface IntrinsicClassAttributes<T> extends RCA<T> {}
  export interface IntrinsicElements extends Intrinsics {}
}
export type { BaseProps };
