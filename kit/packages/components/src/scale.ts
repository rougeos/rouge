// The control scale (kit/design/tokens.md, "Control scale"): one table that every row-height
// control reads its metrics from (button, icon button, text input and area, select trigger,
// segmented control; checkbox and radio rows take its height, text and box). The same size names
// and the same default on every component. Switching the scale is one change: `SCALE` below.
//
// The metrics are applied as the element's own style (which wins over its classes), so a canvas
// entry can draw the candidate scales side by side with `<ScaleContext.Provider>`.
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
   * Lowers a control's label by this much (pt), where the font leaves the text's cap height
   * above the centre: Inter at 12 pt on any line sits 0.37 pt high in its box (measured); half a
   * point puts it 0.12 pt low at scale 2, the nearest a device pixel allows. Applied to the label
   * only (`labelStyle`), so icons and boxes beside it stay centred.
   */
  lower?: number;
}

export interface Scale {
  name: string;
  source: string;
  sizes: Record<ControlSize, ControlMetrics>;
}

/**
 * The candidate scales put to the owner. B is in use: the owner chose it on 2026-12-16 and kept
 * it (T035; D62). A and C stay in the code; their canvas comparison was removed (T145).
 *
 * Checkbox and radio boxes follow the text, not the platform: macOS 27 draws them at 14, 16 and
 * 18 pt (small, regular, large), which the owner found too big at regular and large. Here a box
 * is 12 pt beside 12 pt text, 14 beside 13, 16 beside 14 and 10 beside 11, in every candidate, so
 * the comparison stays fair. The check mark is the box less 2 pt; the radio's dot is 3/7 of it.
 */
export const CANDIDATES: Record<"A" | "B" | "C", Scale> = {
  A: {
    name: "A · 22 / 26 / 32",
    source: "ours today: the review's proposal, nearest the reference app's sizes",
    sizes: {
      small: { height: 22, radius: 8, text: 13, line: 18, pad: 6, icon: 14, gap: 4, box: 14 },
      regular: { height: 26, radius: 10, text: 13, line: 18, pad: 8, icon: 14, gap: 6, box: 14 },
      large: { height: 32, radius: 12, text: 14, line: 20, pad: 12, icon: 16, gap: 6, box: 16 },
    },
  },
  B: {
    name: "B · 20 / 24 / 28",
    source: "current macOS (26 and later): small, regular and large, measured; small at 12 pt text",
    sizes: {
      // Small at 12 pt (the owner, 2026-12-16): a 16 pt line, 2 pt above and below in 20, a
      // 12 pt icon to match the smaller text, and the label lowered half a point (`lower`).
      small: { height: 20, radius: 7, text: 12, line: 16, pad: 6, icon: 12, gap: 4, box: 12, lower: 0.5 },
      regular: { height: 24, radius: 9, text: 13, line: 18, pad: 8, icon: 14, gap: 6, box: 14 },
      large: { height: 28, radius: 10, text: 14, line: 20, pad: 10, icon: 16, gap: 6, box: 16 },
    },
  },
  C: {
    name: "C · 16 / 20 / 28",
    source: "classic macOS (AppKit, 11 to 15): small, regular and large, measured; 11 / 13 / 13 pt text",
    sizes: {
      // 13 pt Inter needs its line cut from 18 to 16 to sit in 20 with a 1 pt border and 1 pt to spare.
      small: { height: 16, radius: 5, text: 11, line: 14, pad: 5, icon: 12, gap: 3, box: 10 },
      regular: { height: 20, radius: 7, text: 13, line: 16, pad: 7, icon: 14, gap: 4, box: 14 },
      large: { height: 28, radius: 10, text: 13, line: 18, pad: 10, icon: 16, gap: 6, box: 14 },
    },
  },
};

/** The scale every control uses. Switching scale is this one line. */
export const SCALE: Scale = CANDIDATES.B;

/** Which scale the controls below use (the canvas's comparison only; apps use `SCALE`). */
export const ScaleContext = createContext<Scale>(SCALE);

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

/** The metrics of a control of `size` under the scale in effect. */
export function useMetrics(size: ControlSize = DEFAULT_SIZE): ControlMetrics {
  return useContext(ScaleContext).sizes[size];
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

/** The style of a control's label: lowered where the scale says (`lower`), its box grown by twice that at the top so it stays centred. */
export function labelStyle(m: ControlMetrics): Record<string, number> | undefined {
  return m.lower ? { pt: m.lower * 2 } : undefined;
}
