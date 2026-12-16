// Types for the intrinsic elements. They replace React DOM's: there is no <div> here.
//
// Names are lower-case like React Native's core components in spirit, but short, because they are
// host primitives, not components: <view> (a box: a flex column unless a class says `flex`/`flex-row`),
// <text>, <input>, <scroll>, and <vlist> (a virtualised list; use <VirtualList> rather than this).
// There is no <image> yet (see README, gaps).
import type { Key, ReactNode, Ref } from "react";
import type { HostNode } from "./reconciler.ts";

/** The compiled form of `className`, produced at build time by @rouge-kit/style. */
export type CompiledStyle = Readonly<Record<string, unknown>>;

export type Role =
  | "button" | "checkbox" | "switch" | "list" | "listitem" | "heading" | "link" | "tab" | "tablist" | "tabpanel"
  | "textbox" | "status" | "dialog" | "window" | "toolbar" | "region" | "main" | "navigation" | "alert" | "separator" | "image"
  | "radio" | "option" | "listbox" | "group" | "none" | "radiogroup" | "slider" | "menu" | "menuitem" | "tooltip";

/** A property evaluated on the drawing thread every frame from a named shared value (Q74). */
export interface Binding {
  /** The bound property; `rotate` is in degrees, `x`, `y` and `blur` in points. */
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
  /** Inline style in our style properties (points), the same shape as compiled classes. */
  style?: CompiledStyle;
  /** Stable id for agents, tests and accessibility (the node's key in the inspect tree). */
  testID?: string;
  id?: string;
  role?: Role;
  "aria-label"?: string;
  /** `"mixed"`: neither on nor off (reported as mixed; selects `checked:` styles). */
  "aria-checked"?: boolean | "mixed";
  "aria-disabled"?: boolean;
  /** A toggle button's state (reported as checked; selects `checked:` styles). */
  "aria-pressed"?: boolean;
  /** A popup or region this element controls is open (selects `open:` styles). */
  "aria-expanded"?: boolean;
  /** Selected, in a list or a set of options (selects `selected:` styles). */
  "aria-selected"?: boolean;
  /** The value is not valid (selects `invalid:` styles). */
  "aria-invalid"?: boolean;
  /** The kind of popup this element opens. */
  "aria-haspopup"?: boolean | "menu" | "listbox" | "dialog" | "tree" | "grid";
  /** The item pointer or keyboard tracking is on, in a menu or list (selects `highlighted:` styles). */
  highlighted?: boolean;
  /** Arrow keys move focus among the focusable elements inside; Tab enters at the selected one. */
  focusGroup?: boolean;
  /** In a focus group, moving focus also presses the element focused (selection follows focus). */
  focusFollows?: boolean;
  /** The window's default action: Return presses it unless the focused control uses Return. */
  defaultAction?: boolean;
  /** The window's cancel action: Escape presses it unless a popup or the focused field uses Escape. */
  cancelAction?: boolean;
  /** Keys this element handles while it or a descendant has focus (`onKeyDown`); each does nothing else. */
  keys?: string[];
  onKeyDown?: (e: KeyDownEvent) => void;
  /** Paint as if in these interaction states, whatever input does: previews and snapshots only. */
  forceState?: ("press" | "focus")[];
  disabled?: boolean;
  focusable?: boolean;
  /** Spring for layout and paint changes: [duration in s, bounce]. */
  spring?: [number, number];
  /** Animate layout changes (position and size) on a default spring. */
  layout?: boolean;
  /** Shared-element transition id: an element leaving and one arriving with the same id morph into each other. */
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
  /** A zoom asked for over this element: a pinch, or Control with the wheel. */
  onZoom?: (e: ZoomEvent) => void;
}

/** A zoom step (protocol event `zoom`). */
export interface ZoomEvent {
  /** Multiplies the current zoom: above 1 zooms in. */
  scale: number;
  /** Where, in the element's own points. */
  x: number;
  y: number;
  /** A pinch begins, changes and ends; a wheel step is a lone `change`. */
  phase: "begin" | "change" | "end";
  /** It came from a wheel (Control with the wheel), not a pinch. */
  wheel: boolean;
}

/** A key named in `keys`, pressed while the element or a descendant had focus. */
export interface KeyDownEvent {
  key: string;
  shift: boolean;
  /** The platform's shortcut modifier: Command on macOS, Control elsewhere. */
  cmd: boolean;
  alt: boolean;
  ctrl: boolean;
  target: HostNode;
}

/** What an <icon> draws: path data on a square grid (SVG path syntax). */
export interface Glyph {
  /** The grid's size in units. Default 24. */
  v?: number;
  /** The outline, stroked with round caps and joins. */
  o: string;
  /** The filled twin, fill only (non-zero winding), when there is one. */
  f?: string;
}

export interface IconProps extends BaseProps {
  glyph: Glyph;
  /** The outline's stroke width in grid units. Default 2. */
  stroke?: number;
  /** Draw the filled twin, when the glyph has one. */
  filled?: boolean;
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
  /** A frame is waiting for these rows (`last` exclusive): render them now. Falls back to `onRange`. */
  onRows?: (first: number, last: number) => void;
}

/** A list whose rows the core builds from a template; use <TemplateList> rather than this. */
export interface TListProps extends BaseProps {
  template: object;
  keyField?: string;
  items: readonly unknown[];
  estimate: number;
  onRange?: (first: number, last: number) => void;
  onRowAction?: (key: string, action: number) => void;
}

/** A picture another producer draws and replaces over time (a web view's page): `source` names it. */
export interface SurfaceProps extends BaseProps {
  source: string;
}

export interface Intrinsics {
  surface: SurfaceProps;
  view: BaseProps;
  text: BaseProps;
  input: InputProps;
  scroll: ScrollProps;
  vlist: VListProps;
  icon: IconProps;
  tlist: TListProps;
}
