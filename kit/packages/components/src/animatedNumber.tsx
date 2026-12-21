// AnimatedNumber: a number whose changed digits roll when its value changes, the rest staying
// still, as SwiftUI's numeric text transition does (kit/docs/proposals/controls-inventory.md, "The
// animated number, in full"; D201: the one lively piece agreed, an exception to the rule of no
// motion for its changes only).
//
// How it is built. The formatted text is split into cells (number-cells.ts): the text before the
// first digit and after the last stay whole, and each character between is a text element of its
// own, keyed by its place counted from the end and, for a digit, by the digit. A digit that
// changes is a new element: the old one is removed and leaves on a roll (`exit-children-roll-*`
// on the row, which says how the children a change removes leave, since only that change knows
// its direction), the new one enters on the roll of the same direction (`enter-roll-*`), and a
// digit that did not change keeps its element and does not move. The roll goes beyond the
// line, over what is around it (which does not move), unless `isClipped` clips it to the line.
// Places move on a spring: when a digit's width changes (proportional figures) or the count of
// digits does, the digits slide to their new places and the row's width follows on the same
// spring, and so does whatever sits beside it in the same row (the core's layout flow). The first
// render, and a hot reload, draw the value at rest: a digit enters on a roll only when a change
// made it. As a digit rolls it fades with a blur (`blur-fade`, by its size unless
// `blurFade` says otherwise): the leaving one blurs as it fades out, the entering one sharpens as
// it comes in (the owner, 2026-12-21: "It should blur fade and not just fade"). Under reduced
// motion the roll drops its travel and its blur and keeps a short fade (kit/docs/backend.md). A
// change that comes less than 350 ms after the last one swaps at once, so that a number changing
// faster than it can roll is read in every frame (the latest value wins, shown in the frame it
// arrives); rolling resumes when changes slow.
//
// The spring is the design's `spring-settle` (0.35 s, overshoot under 1%): a proposal for the
// owner to judge in the canvas.
import { useLayoutEffect, useRef, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Row } from "./row.tsx";
import { formatNumber, numberCells, rollOf, type AnimatedNumberFormat, type RollDirection } from "./number-cells.ts";

//
// Constants.
//

// How soon after a change another one swaps at once instead of rolling: the spring's response.
const QUICK_MS = 350;

//
// Props.
//

export interface AnimatedNumberProps {
  /** The number shown. */
  readonly value: number;
  /** How it is written (number-cells.ts); a plain grouped integer when absent. */
  readonly format?: AnimatedNumberFormat;
  /** The locale its digits and separators follow; the system's when absent. */
  readonly locale?: string;
  /** Which way changed digits roll; by the value when absent (up as it grows). */
  readonly direction?: RollDirection;
  /** Every digit as wide as the others (tabular figures), so that the text does not shift as
   *  digits change: for a clock or a countdown. Off, a change of width slides its neighbors. */
  readonly hasSteadyWidth?: boolean;
  /** Announce each change to assistive technology, as a status. Off by default: a countdown
   *  would speak every second. Either way it is read as one value, never digit by digit. */
  readonly isLive?: boolean;
  /** The text's size, ink and weight, as Text's; inherited from the text around it when absent. */
  readonly size?: "xs" | "sm" | "base" | "lg" | "xl";
  readonly tone?: "primary" | "secondary" | "tertiary" | "danger";
  readonly weight?: "normal" | "medium" | "semibold";
  /** How much a digit blurs as it fades in or out of its roll: by the text's size (the
   *  default: an eighth of a digit's smaller side, at least 2 points), a radius in points, or
   *  `none` for a plain fade. */
  readonly blurFade?: "bySize" | "none" | 1 | 2 | 3 | 4 | 6 | 8 | 12;
  /** Clip the roll to the line: a digit is seen only inside the text's bounds. Off, the digits
   *  roll and blur beyond the line, over what is around it, which does not move. */
  readonly isClipped?: boolean;
  /** The number's test id. Each digit's is `<id>-<place>-<digit>` (the place counted from the
   *  end, 0 for the last), with `-s<n>` after it once the number has swapped at once n times. */
  readonly testID?: string;
}

//
// Style.
//

const Layout = tiwi(Row)`
  shrink-0
  spring-settle

  ${{
    clip: `overflow-hidden`,
    roll: {
      up: `exit-children-roll-up`,
      down: `exit-children-roll-down`,
    },
    blur: {
      bySize: `blur-fade`,
      none: `blur-fade-none`,
      pt1: `blur-fade-1`,
      pt2: `blur-fade-2`,
      pt3: `blur-fade-3`,
      pt4: `blur-fade-4`,
      pt6: `blur-fade-6`,
      pt8: `blur-fade-8`,
      pt12: `blur-fade-12`,
    },
    steady: `tabular-nums`,
    size: {
      xs: `text-xs`,
      sm: `text-sm`,
      base: `text-base`,
      lg: `text-lg`,
      xl: `text-xl`,
    },
    tone: {
      primary: `text-primary`,
      secondary: `text-secondary`,
      tertiary: `text-tertiary`,
      danger: `text-danger`,
    },
    weight: {
      normal: `font-normal`,
      medium: `font-medium`,
      semibold: `font-semibold`,
    },
  }}
`;

const Digit = tiwi.text`
  shrink-0
  spring-settle

  ${{
    enter: {
      up: `enter-roll-up`,
      down: `enter-roll-down`,
    },
    blur: {
      bySize: `blur-fade`,
      none: `blur-fade-none`,
      pt1: `blur-fade-1`,
      pt2: `blur-fade-2`,
      pt3: `blur-fade-3`,
      pt4: `blur-fade-4`,
      pt6: `blur-fade-6`,
      pt8: `blur-fade-8`,
      pt12: `blur-fade-12`,
    },
  }}
`;

// A separator, a sign, a unit: never rolls in; slides with the row. (One at the front that goes
// with a digit, as the comma of 1,000 going to 999, leaves on the roll with it.)
const Mark = tiwi.text`
  shrink-0
`;

//
// Component.
//

export const AnimatedNumber: FC<AnimatedNumberProps> = props => {
  const { value, format = { kind: "number" }, locale, direction = "byValue", blurFade = "bySize", isClipped = false, hasSteadyWidth, isLive, size, tone, weight, testID } = props;
  const text = formatNumber(value, format, locale);
  const blur = typeof blurFade === "number" ? (`pt${blurFade}` as const) : blurFade;
  const cells = numberCells(text);
  // What was last drawn, and how each digit drawn then entered: read here, written once the
  // change is committed, so a render React throws away changes nothing.
  const drawn = useRef<{ value: number; text: string; roll: "up" | "down"; changedAt: number; swaps: number; enters: Map<string, "up" | "down" | undefined> } | undefined>(undefined);
  const last = drawn.current;
  const isChange = last !== undefined && last.text !== text;
  const roll = !last ? "up" : isChange ? rollOf(last.value, value, direction) : last.roll;
  // A change that comes while the last one is still rolling swaps the whole number at once:
  // rolled, a digit replaced again before its roll had shown it would never show, and a number
  // changing every frame would be blank until it stopped. Every digit is drawn again, at rest (a
  // new key: a digit still rolling in would otherwise stay hidden), and the old ones go at once.
  // Rolling resumes once changes slow down.
  const isQuick = isChange && performance.now() - last.changedAt < QUICK_MS;
  const swaps = (last?.swaps ?? 0) + (isQuick ? 1 : 0);
  // The swap's count is in the digits' test ids too: an element's test id is its identity below
  // React, so a digit whose test id stayed would carry on with its roll.
  const digitKey = (key: string, digit: string) => `${key}-${digit}${swaps ? `-s${swaps}` : ""}`;
  // A digit made by a change rolls in; one drawn in the first render, or by a quick change,
  // appears at rest, and a digit that stays keeps the entrance it was made with (changing it
  // would touch a running roll).
  const enters = new Map(cells.filter((c) => c.isDigit).map((c) => {
    const key = digitKey(c.key, c.text);
    return [key, !last || isQuick ? undefined : last.enters.has(key) ? last.enters.get(key) : roll] as const;
  }));

  useLayoutEffect(() => {
    // The first render is no change: a change right after it rolls, as nothing is rolling then.
    drawn.current = { value, text, roll, changedAt: isChange ? performance.now() : (last?.changedAt ?? -Infinity), swaps, enters };
  });

  return (
    <Layout $roll={isQuick ? undefined : roll} $clip={isClipped} $blur={blur} $steady={hasSteadyWidth} $size={size} $tone={tone} $weight={weight} role={isLive ? "status" : undefined} aria-label={text} testID={testID}>
      {cells.map((c) => (c.isDigit
        ? <Digit key={digitKey(c.key, c.text)} $enter={enters.get(digitKey(c.key, c.text))} $blur={blur} role="none" testID={testID && `${testID}-${digitKey(c.key, c.text)}`}>{c.text}</Digit>
        : <Mark key={c.key} role="none" testID={testID && `${testID}-${c.key}`}>{c.text}</Mark>))}
    </Layout>
  );
};
