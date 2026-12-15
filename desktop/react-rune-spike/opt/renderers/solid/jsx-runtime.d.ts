// JSX types for the Solid port (tsconfig: jsxImportSource "rune-solid", mapped here). Solid's own
// JSX namespace describes HTML and SVG, and its `text` and `input` clash with ours, so the port
// gets a namespace of its own: Solid's Element type with Rune's intrinsic elements. Handlers and
// props follow packages/rune-react/src/elements.ts.
import type { JSX as SolidJSX } from "solid-js";
import type { Binding, Role, CompiledStyle } from "../../../packages/rune-react/src/elements.ts";
import type { RNode } from "../bridge.ts";

interface BaseProps {
  children?: SolidJSX.Element;
  /** Tailwind classes, compiled away at build time into `tw`. */
  className?: string | CompiledStyle;
  style?: CompiledStyle;
  testID?: string;
  id?: string;
  role?: Role;
  "aria-label"?: string;
  "aria-checked"?: boolean;
  "aria-disabled"?: boolean;
  disabled?: boolean;
  focusable?: boolean;
  spring?: [number, number];
  layout?: boolean;
  matched?: string;
  bind?: Binding[];
  drag?: { axis?: "x" | "y" | "xy"; value?: string; spring?: [number, number] };
  measure?: boolean;
  index?: number;
  ref?: RNode | ((n: RNode) => void);
  onPress?: (e: { type: "press"; target: RNode }) => void;
  onDoublePress?: (e: unknown) => void;
  onFocus?: (e: unknown) => void;
  onBlur?: (e: unknown) => void;
  onHoverChange?: (hovered: boolean) => void;
  onHoverIn?: () => void;
  onHoverOut?: () => void;
}
interface InputProps extends BaseProps {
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
interface ScrollProps extends BaseProps {
  horizontal?: boolean;
  scrollValue?: string;
  onScroll?: (pos: { x: number; y: number }) => void;
}
interface VListProps extends BaseProps {
  count: number;
  estimate: number;
  onRange?: (first: number, last: number) => void;
}

export namespace JSX {
  type Element = SolidJSX.Element;
  interface ElementClass {}
  interface ElementAttributesProperty {}
  interface ElementChildrenAttribute { children: {} }
  interface IntrinsicAttributes {}
  interface IntrinsicElements {
    view: BaseProps;
    text: BaseProps;
    input: InputProps;
    scroll: ScrollProps;
    vlist: VListProps;
  }
}
