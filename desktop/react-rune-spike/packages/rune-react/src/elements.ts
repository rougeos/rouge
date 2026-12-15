// Types for the intrinsic elements. They replace React DOM's: there is no <div> here.
//
// Names are lower-case like React Native's core components in spirit, but short, because they are
// host primitives, not components: <view> (a box: a flex column unless a class says `flex`/`flex-row`),
// <text>, <input>, <scroll>, and <vlist> (a virtualised list; use <VirtualList> rather than this).
// There is no <image> yet (see README, gaps).
import type { Key, ReactNode, Ref } from "react";
import type { HostNode } from "./reconciler.ts";

/** The compiled form of `className`, produced at build time by tailwind-rune. */
export type CompiledStyle = Readonly<Record<string, unknown>>;

export type Role =
  | "button" | "checkbox" | "switch" | "list" | "listitem" | "heading" | "link" | "tab" | "tablist" | "tabpanel"
  | "textbox" | "status" | "dialog" | "toolbar" | "region" | "main" | "navigation" | "alert" | "separator" | "image"
  | "radio" | "option" | "listbox" | "group" | "none";

/** A property evaluated in Rust every frame from a named shared value (Q74, option b). */
export interface Binding {
  p: "opacity" | "x" | "y" | "scale" | "rotate" | "blur";
  /** Name of a shared value: a <scroll scrollValue="..."> offset or a drag's travel. */
  src: string;
  /** Input range of the source, output range of the property (clamped unless `extend`). */
  i: [number, number];
  o: [number, number];
  extend?: boolean;
}

export interface BaseProps {
  key?: Key | null;
  ref?: Ref<HostNode>;
  children?: ReactNode;
  /** Tailwind classes, compiled away at build time into `tw`. */
  className?: string;
  /** Inline style in Rune's own units (points), same shape as compiled classes. */
  style?: CompiledStyle;
  /** Stable id for agents, tests and accessibility (becomes the Rune key). */
  testID?: string;
  id?: string;
  role?: Role;
  "aria-label"?: string;
  "aria-checked"?: boolean;
  "aria-disabled"?: boolean;
  disabled?: boolean;
  focusable?: boolean;
  /** Spring for layout and paint changes: [duration in s, bounce]. */
  spring?: [number, number];
  /** Animate layout changes (position and size) on a default spring. */
  layout?: boolean;
  /** Shared-element transition id (Rune's `matched`). */
  matched?: string;
  bind?: Binding[];
  /** Drag this element; it springs back on release and publishes its travel as `value`. */
  drag?: { axis?: "x" | "y" | "xy"; value?: string; spring?: [number, number] };
  /** Publish the drawn rect so `native.rect(ref)` can read it synchronously. */
  measure?: boolean;
  /** Row index inside a <vlist> (set by <VirtualList>). */
  index?: number;
  onPress?: (e: { type: "press"; target: HostNode }) => void;
  onDoublePress?: (e: unknown) => void;
  onFocus?: (e: unknown) => void;
  onBlur?: (e: unknown) => void;
  onHoverChange?: (hovered: boolean) => void;
  onHoverIn?: () => void;
  onHoverOut?: () => void;
}

export interface InputProps extends BaseProps {
  value?: string;
  defaultValue?: string;
  placeholder?: string;
  secure?: boolean;
  multiline?: boolean;
  autoFocus?: boolean;
  onChangeText?: (text: string) => void;
  onChange?: (e: { target: { value: string } }) => void;
  onSubmit?: (text: string) => void;
}

export interface ScrollProps extends BaseProps {
  horizontal?: boolean;
  /** Publish the vertical offset as a shared value for `bind`. */
  scrollValue?: string;
  onScroll?: (pos: { x: number; y: number }) => void;
}

export interface VListProps extends BaseProps {
  count: number;
  estimate: number;
  onRange?: (first: number, last: number) => void;
}

export interface Intrinsics {
  view: BaseProps;
  text: BaseProps;
  input: InputProps;
  scroll: ScrollProps;
  vlist: VListProps;
}
