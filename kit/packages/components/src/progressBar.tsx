// ProgressBar: how much of something is done, or that it is under way while its total is not known
// yet (a folder still being counted).
//
// Ours (T804), drawn as the slider's track is: a 6 pt capsule in fill-3, filled with the accent
// from its start. The bar is all it draws: the words beside it ("42 of 100 MB") are the app's.
//   - A share greater than none shows at least a round end, 6 pt, so that a start is seen.
//   - A new share is moved to (`motion-resize`), from where the last one is drawn.
//   - Total not known: a segment of the accent goes from one end to the other and back, on a track
//     tinted with the accent. The renderer runs it, the app does nothing. Its place at rest is
//     before the track's start: with reduced motion, where loops stop, the tinted track stands
//     alone. A segment stopped inside it would read as a share, which nobody knows.
//   - Nothing to press or focus, and no hover.
// Assistive technology is given the name and the share in whole percents, so that a copy of a
// million parts changes it a hundred times at most; it is read when asked for, never announced.
import type { FC } from "react";
import type { Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { Row } from "./row.tsx";

//
// Constants.
//

/** The segment's width, as a share of the track. */
const SEGMENT = 0.4;
/** Seconds for the segment to go to the far end and come back. */
const PERIOD = 2.4;
/** The segment at rest just before the track's start, and its way to just past the end, which the
 *  loop counts in the segment's own widths. */
const PLACE = { abs: [`${-SEGMENT * 100}%`, 0], w: `${SEGMENT * 100}%`, loop: { k: "slide", p: PERIOD, to: [1 + 1 / SEGMENT, 0] } };

//
// Props.
//

export interface ProgressBarProps {
  /** The accessible name: what is under way (`` t`Copying 3 items` ``). */
  readonly label: Text;
  /** How much is done, 0 to 1; undefined while the total is not known. */
  readonly value: number | undefined;
  readonly testID?: string;
}

//
// Style.
//

const Track = tiwi(Row)`
  relative
  w-full
  h-1.5
  shrink-0
  overflow-hidden
  rounded-full
  corner-continuous
  bg-fill-3

  ${{
    pending: `bg-accent/20`,
  }}
`;

const Fill = tiwi.view`
  h-full
  min-w-1.5
  rounded-full
  corner-continuous
  bg-accent
  motion-resize
`;

const Segment = tiwi.view`
  absolute
  h-full
  rounded-full
  corner-continuous
  bg-accent
`;

//
// Component.
//

export const ProgressBar: FC<ProgressBarProps> = props => {
  const { label, value, testID } = props;
  const share = value === undefined ? undefined : Math.min(1, Math.max(0, value));

  return (
    // The core has no role of its own for progress yet: a group with a range (T804).
    <Track $pending={share === undefined} role="group" aria-label={label}
      range={share === undefined ? undefined : { v: Math.floor(share * 100), min: 0, max: 100 }} testID={testID}>
      {share === undefined ? <Segment style={PLACE} role="none" />
        : share > 0 ? <Fill style={{ w: `${share * 100}%` }} role="none" />
        : undefined}
    </Track>
  );
};
