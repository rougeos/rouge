// The spinner: something is being waited for (T1609). A whole ring in the surrounding color, faint,
// and on it an arc. While how long it takes is not known, the arc is a third of the ring and goes
// around once in 0.96 s; where motion is reduced it fades in place. With a `value` it shows that
// share instead, from twelve o'clock (T1925), moving as the progress bar does (useShareMotion.ts).
// The arc turns on to twelve as it takes its length, so an app that learns the share later swaps
// nothing. It appears after 0.3 s, so that something quick shows none; `isImmediate` shows it at once,
// for a place that a press has just emptied.
import { useRef, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { Icon } from "@rouge-kit/icons";
import { t, type Text } from "@rouge-kit/intl";
import { useShareMotion } from "./useShareMotion.ts";

//
// Types.
//

/** The side in points: beside 12 pt text, in a control or a row, larger, in an empty view. */
export type SpinnerSize = 12 | 16 | 20 | 32;

export type SpinnerTone = "text" | "accent";

//
// Constants.
//

// In the icons' 24 unit grid: a ring of radius 9, and the 115 degrees of it from twelve o'clock.
const RING: Icon = { name: "spinner-ring", o: "M12 3a9 9 0 1 1 0 18a9 9 0 1 1 0 -18" };

/** The arc's share of the ring while the total is not known: 115 degrees. */
const TURNING = 115 / 360;

const ARC: Icon = { name: "spinner-arc", o: "M12 3A9 9 0 0 1 20.157 15.804" };

// The line's width in grid units: heavier where the spinner is small.
const STROKES: Record<SpinnerSize, number> = { 12: 2.4, 16: 2.1, 20: 2, 32: 1.9 };

//
// Props.
//

interface SpinnerProps {
  readonly size?: SpinnerSize;
  /** `text`, the default, is the color of the text around it. */
  readonly tone?: SpinnerTone;
  /** What a screen reader says is being waited for. */
  readonly label?: Text;
  /** How much is done, 0 to 1; undefined while the total is not known. */
  readonly value?: number | undefined;
  /** No wait and no fade: the ring is there in the frame it is mounted in. Only where the spinner
   *  takes the place of what was just pressed, which would otherwise be left empty. */
  readonly isImmediate?: boolean;
  /** It stops where it is and stays a sign, so that a wait that may never end does not keep a display
   *  drawing. */
  readonly isStill?: boolean;
  /** Only drawn: what holds it says what is waited for. */
  readonly isDecorative?: boolean;
  readonly testID?: string;
}

//
// Style.
//

const Box = tiwi.view`
  shrink-0

  ${{
    waits: `
      enter-standard
      enter-delay-300
    `,
  }}

  ${{
    tone: {
      text: "",
      accent: `text-accent`,
    },
  }}
`;

const Track = tiwi.icon`
  absolute
  start-0
  top-0

  opacity-20
`;

const Arc = tiwi.icon`
  absolute
  start-0
  top-0

  ${{
    turning: `loop-turn`,
  }}
`;

//
// Component.
//

export const Spinner: FC<SpinnerProps> = props => {
  const { size = 16, tone = "text", label = t`Loading`, value, isImmediate, isStill, isDecorative, testID } = props;
  const side = { w: size, h: size };
  const { share, percent, seconds } = useShareMotion(value);
  const isTurning = share === undefined;
  // Once it has known, it goes on drawing its arc as a share while it does not know again, so
  // that the way back is one movement too.
  const hasKnown = useRef(false);
  hasKnown.current ||= !isTurning;
  const arc = share ?? (hasKnown.current ? TURNING : undefined);

  return (
    <Box $waits={!isImmediate} $tone={tone} style={side} role={isDecorative ? "none" : isTurning ? "status" : "progressbar"} aria-label={isDecorative ? undefined : label}
      range={percent === undefined ? undefined : { v: percent, min: 0, max: 100 }} testID={testID}>
      <Track glyph={RING} filled={false} stroke={STROKES[size]} style={side} role="none" />
      <Arc $turning={isTurning && !isStill} glyph={ARC} filled={false} stroke={STROKES[size]} role="none"
        style={{ ...side, arc, motion: seconds === undefined ? undefined : { d: seconds, e: [0, 0, 1, 1] } }} />
    </Box>
  );
};
