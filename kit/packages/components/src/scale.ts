// The control scale (kit/design/tokens.md, "Control scale"): one table that every row-height
// control reads its metrics from (button, icon button, text input and area, select trigger,
// segmented control; checkbox and radio rows take its height, text and box). The same size names
// and the same default on every component. Switching the scale is one change: `SCALE` below.
//
// The metrics are applied as the element's own style (which wins over its classes).
// test/checks.mjs measures every control's drawn height at every size against these tables, and
// test/style-rules.test.mjs fails on a component that sets a control height of its own.
import { createContext, useContext } from "react";
import { InToolbar } from "./toolbar-context.ts";

export type ControlSize = "small" | "regular" | "large";
export const CONTROL_SIZES: readonly ControlSize[] = ["small", "regular", "large"];
export const DEFAULT_SIZE: ControlSize = "regular";

export interface ControlMetrics {
  /** Height of the control, and the side of an icon button (pt). */
  height: number;
  /** Corner radius (pt), drawn as a continuous corner. */
  radius: number;
  /** Text size and line height (pt). */
  text: number;
  line: number;
  /** Padding at each side of a text control (pt). */
  pad: number;
  /** Icon size (pt), stroke 1.75. */
  icon: number;
  /** Space between an icon and its label (pt). */
  gap: number;
  /** The checkbox's and radio's box (pt). */
  box: number;
  /**
   * Lowers a control's label by this much (pt; raises it, below zero), so that its glyphs sit on
   * whole device pixels at scales 1 and 2. A line of an odd number of points (15, 17) centred in
   * a control of even height starts on a half point, and the renderer rounds twice: the text's
   * box to the device pixel (half up), then the baseline within the line; the control itself may
   * sit on a half point too (a copy button in a code view's header). Each size's value is the
   * middle of the range that draws its glyphs on the device pixels they had on the earlier, taller
   * lines in all four cases (scale 1 and 2, the control on a whole or a half point), measured
   * pixel for pixel in the canvas (T212): small 0.25 to 0.44, regular 0 to 0.19, large -0.25 to
   * -0.06. test/cap-centring.mjs holds every label's cap height on the control's centre. Applied to the label only (`labelStyle`), so icons and boxes beside it stay centred.
   */
  lower: number;
}

export interface Scale {
  name: string;
  source: string;
  sizes: Record<ControlSize, ControlMetrics>;
}

/**
 * The scale every control uses: 20 / 24 / 28, current macOS's sizes. The owner chose it from three
 * candidates on 2026-12-16 and kept it (T035; D62); the other two and their canvas comparison
 * were removed (T145). Switching scale is changing this table.
 *
 * Checkbox and radio boxes follow the text, not the platform: macOS 27 draws them at 14, 16 and
 * 18 pt (small, regular, large), which the owner found too big at regular and large. Here a box
 * is 12 pt beside 12 pt text, 14 beside 13 and 16 beside 14. The check mark is the box less 2 pt;
 * the radio's dot is 3/7 of it.
 */
export const SCALE: Scale = {
  name: "20 / 24 / 28",
  source: "current macOS (26 and later): small, regular and large, measured; small at 12 pt text",
  sizes: {
    // Small at 12 pt (the owner, 2026-12-16), with a 12 pt icon to match the smaller text. Each
    // line is macOS's for its text (D98: 15, 16 and 17 pt), and each label is moved by `lower`.
    small: { height: 20, radius: 7, text: 12, line: 15, pad: 6, icon: 12, gap: 4, box: 12, lower: 0.375 },
    regular: { height: 24, radius: 9, text: 13, line: 16, pad: 8, icon: 14, gap: 6, box: 14, lower: 0.125 },
    large: { height: 28, radius: 10, text: 14, line: 17, pad: 10, icon: 16, gap: 6, box: 16, lower: -0.125 },
  },
};

/** The size of a control placed in a window's toolbar when it is given none: large, the sidebar
 *  rows' height (the owner, 2026-12-16, T013: "one size up for the controls in the toolbar, so
 *  that they're the same size as the sidebar rows"). */
export const TOOLBAR_SIZE: ControlSize = "large";

/** The size of the controls in the toolbar of the window this is in: set by WindowFrame
 *  (`toolbarSize`, TOOLBAR_SIZE by default), which sizes its bar from it. */
export const ToolbarSizeContext = createContext<ControlSize>(TOOLBAR_SIZE);

/** A control's size: the one given, or the default for where it is (the window's toolbar size
 *  in a toolbar, DEFAULT_SIZE elsewhere). */
export function useControlSize(size?: ControlSize): ControlSize {
  const inToolbar = useContext(InToolbar);
  const toolbarSize = useContext(ToolbarSizeContext);
  return size ?? (inToolbar ? toolbarSize : DEFAULT_SIZE);
}

/** The metrics of a control of `size`. */
export function useMetrics(size: ControlSize = DEFAULT_SIZE): ControlMetrics {
  return SCALE.sizes[size];
}

/** The style of a row-height text control: height, radius, text, side padding, gap. */
export function controlStyle(m: ControlMetrics, opts: { pill?: boolean; pad?: boolean; gap?: boolean } = {}) {
  const s: Record<string, number> = { h: m.height, radius: opts.pill ? m.height / 2 : m.radius, size: m.text, lh: m.line };
  // pl and pr are the core's padding names, which have no start and end forms yet (D75; the
  // reading direction is open, Q86). Symmetric here, so nothing flips.
  if (opts.pad !== false) { s.pl = m.pad; s.pr = m.pad; }
  if (opts.gap !== false) s.gap = m.gap;
  return s;
}

/** The style of a control's label: lowered where the scale says (`lower`), its box grown by twice that at the top so it stays centred (raised, where `lower` is below zero: grown at the bottom). */
export function labelStyle(m: ControlMetrics): Record<string, number> | undefined {
  if (!m.lower) return undefined;
  return m.lower > 0 ? { pt: m.lower * 2 } : { pb: -m.lower * 2 };
}
