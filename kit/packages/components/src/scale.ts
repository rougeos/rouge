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
}

export interface Scale {
  name: string;
  source: string;
  sizes: Record<ControlSize, ControlMetrics>;
}

/** The candidate scales put to the owner (canvas: "Control sizes"). */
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
    source: "current macOS (26 and later): small, regular and large, measured",
    sizes: {
      small: { height: 20, radius: 7, text: 13, line: 18, pad: 6, icon: 14, gap: 4, box: 14 },
      regular: { height: 24, radius: 9, text: 13, line: 18, pad: 8, icon: 14, gap: 6, box: 16 },
      large: { height: 28, radius: 10, text: 14, line: 20, pad: 10, icon: 16, gap: 6, box: 18 },
    },
  },
  C: {
    name: "C · 16 / 20 / 28",
    source: "classic macOS (AppKit, 11 to 15): small, regular and large, measured; 11 / 13 / 13 pt text",
    sizes: {
      // 13 pt Inter needs its line cut from 18 to 16 to sit in 20 with a 1 pt border and 1 pt to spare.
      small: { height: 16, radius: 5, text: 11, line: 14, pad: 5, icon: 12, gap: 3, box: 12 },
      regular: { height: 20, radius: 7, text: 13, line: 16, pad: 7, icon: 14, gap: 4, box: 14 },
      large: { height: 28, radius: 10, text: 13, line: 18, pad: 10, icon: 16, gap: 6, box: 18 },
    },
  },
};

/** The scale every control uses. Switching scale is this one line. */
export const SCALE: Scale = CANDIDATES.A;

/** Which scale the controls below use (the canvas's comparison only; apps use `SCALE`). */
export const ScaleContext = createContext<Scale>(SCALE);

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
