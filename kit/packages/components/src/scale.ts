// The control scale (kit/design/tokens.md, "Control scale"): one table that every row-height
// control reads its metrics from (button, icon button, text input and area, select trigger,
// segmented control; checkbox and radio rows take its height, text and box). The same size names
// and the same default on every component. Switching the scale is one change: `SCALE` below.
//
// The metrics are applied as the element's own style (which wins over its classes).
// test/checks.mjs measures every control's drawn height at every size against these tables, and
// test/style-rules.test.mjs fails on a component that sets a control height of its own.
//
// A control given no size takes the size of where it is (`ControlSizeContext`): large in a
// dialog, the window's toolbar size in a toolbar, regular in a popover and everywhere else.
import { createContext, useContext } from "react";

export type ControlSize = "small" | "regular" | "large";
export const CONTROL_SIZES: readonly ControlSize[] = ["small", "regular", "large"];
export const DEFAULT_SIZE: ControlSize = "regular";

export interface ControlMetrics {
  /** Height of the control, and the side of an icon button (pt). */
  height: number;
  /** Corner radius (pt), drawn as a continuous corner. */
  radius: number;
  /** Text size and line height (pt). The line is macOS's for the size (D98), which is also the
   *  font's own line, the height of its caret (round(ascender) + round(descender)): in a field,
   *  caret, a line's selection highlight and the line are one height, as AppKit draws them (T207;
   *  kit/docs/caret.md, "Selection"). */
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
   * -0.06. Applied to the label only (`labelStyle`), so icons and boxes beside it stay centred,
   * and to a field's text (`fieldInset`). test/cap-centring.mjs holds every label's cap height
   * on the control's centre.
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

/** The size of a control placed in a dialog when it is given none: large (the owner,
 *  2026-12-21, T286: "in dialogs (not small popovers), let's use the large controls"). */
export const DIALOG_SIZE: ControlSize = "large";

/** The size a control takes here when it is given none. Set by Toolbar (the window's toolbar
 *  size), Dialog (DIALOG_SIZE) and Popover (DEFAULT_SIZE, so a popover opened inside a dialog
 *  keeps the regular size); DEFAULT_SIZE outside them. */
export const ControlSizeContext = createContext<ControlSize>(DEFAULT_SIZE);

/** A control's size: the one given, which always wins, or the size of where it is. */
export function useControlSize(size?: ControlSize): ControlSize {
  // Read whether or not a size is given: a hook is called on every render.
  const here = useContext(ControlSizeContext);
  return size ?? here;
}

/**
 * T1601, a compare entry's options for the one text size of the toolbar and the sidebar, set only
 * by "Window: text sizes (compare)"; goes, with every read of it, when the owner has chosen.
 * `toolbar13`: large controls outside dialogs at 13 pt. `sidebar14`: the sidebar and the window's
 * title at 14 pt. `large13`: every large control at 13 pt, a dialog's too.
 */
export type TextSizes = "today" | "toolbar13" | "sidebar14" | "large13";
export const TextSizesContext = createContext<TextSizes>("today");

/** Large with 13 pt text: its 16 pt line starts on a whole point in 28, so `lower` is regular's. */
const LARGE_13: ControlMetrics = { ...SCALE.sizes.large, text: 13, line: 16, lower: 0.125 };

/** The metrics of a control of `size`. */
export function useMetrics(size: ControlSize = DEFAULT_SIZE): ControlMetrics {
  const sizes = useContext(TextSizesContext);
  if (size === "large" && (sizes === "toolbar13" || sizes === "large13")) return LARGE_13;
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

/**
 * The padding above and below a single-line field's text (a text input, a growing text area at
 * one line), inside its 1 pt border: its line centred in the control and moved by `lower`, the
 * same rule as a label's (`labelStyle`), so a field's text sits on the device pixels a button's
 * does; the caret and the highlight, the line box, move with it. (T207 first raised a field's
 * 17 pt line an eighth of a point where it started on a half point; `lower` now carries that.)
 */
export function fieldInset(m: ControlMetrics): { pt: number; pb: number } {
  const pad = (m.height - 2 - m.line) / 2;
  return { pt: pad + m.lower, pb: pad - m.lower };
}

/** The style of a label that wraps, in a row that grows with it: its first line sits where a one-line
 *  label does (centred in a row of the control's height, moved by `lower`). */
export function wrappingLabelStyle(m: ControlMetrics): { pt: number; pb: number } {
  const pad = (m.height - m.line) / 2;
  return { pt: pad + m.lower, pb: pad - m.lower };
}

/** The style of a control's label: lowered where the scale says (`lower`), its box grown by twice that at the top so it stays centred (raised, where `lower` is below zero: grown at the bottom). */
export function labelStyle(m: ControlMetrics): Record<string, number> | undefined {
  if (!m.lower) return undefined;
  return m.lower > 0 ? { pt: m.lower * 2 } : { pb: -m.lower * 2 };
}
