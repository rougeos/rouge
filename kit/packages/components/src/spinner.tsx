// The spinner: something is being waited for, and how long it takes is not known (T1609). A whole
// ring in the surrounding color, faint, and an arc of a third of it that goes around once in
// 0.96 s. The renderer turns it, and fades the arc in place where motion is reduced. It appears
// after 0.3 s, so that something quick shows none.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { Icon } from "@rouge-kit/icons";
import { t, type Text } from "@rouge-kit/intl";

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
  readonly testID?: string;
}

//
// Style.
//

const Box = tiwi.view`
  shrink-0

  enter-standard
  enter-delay-300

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

  loop-turn
`;

//
// Component.
//

export const Spinner: FC<SpinnerProps> = props => {
  const { size = 16, tone = "text", label = t`Loading`, testID } = props;
  const side = { w: size, h: size };

  return (
    <Box $tone={tone} style={side} role="status" aria-label={label} testID={testID}>
      <Track glyph={RING} filled={false} stroke={STROKES[size]} style={side} role="none" />
      <Arc glyph={ARC} filled={false} stroke={STROKES[size]} style={side} role="none" />
    </Box>
  );
};
