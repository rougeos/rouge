// ProgressBar: how much of something is done, or that it is under way while its total is not known
// yet (a folder still being counted).
//
// Ours (T804), drawn as the slider's track is: a 6 pt capsule in fill-3, filled with the accent
// from its start. The bar is all it draws: the words beside it ("42 of 100 MB") are the app's.
//   - A share greater than none shows at least a round end, 6 pt, so that a start is seen.
//   - The fill goes evenly to a new share, over about the time between the last two shares it was
//     given (0.2 to 2 s): updates once a second make one movement that does not stop. It is so one
//     update behind and never shows more than was measured. Done comes in 0.2 s; a share that goes
//     down is set at once. The renderer runs it; the app renders only when the share changes.
//   - Total not known: segments of the accent cross a track tinted with the accent, slowing in the
//     middle, the next coming in as the one before goes out, so that the track is never left empty
//     and nothing jumps. With reduced motion, where the renderer holds a loop halfway, both are
//     then just outside the track and the tinted track stands alone: a segment resting inside it
//     would read as a share, which nobody knows. With reduced motion the renderer also sets a new
//     share at once.
//   - Nothing to press or focus, and no hover.
// Assistive technology is given the name and the share in whole percents, so that a copy of a
// million parts changes it a hundred times at most; it is read when asked for, never announced.
import { useRef, type FC } from "react";
import type { Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { Row } from "./row.tsx";

//
// Constants.
//

/** The shortest and the longest time, in seconds, the fill takes to a new share. */
const QUICK = 0.2;
const SLOW = 2;
/** The fill takes this much longer than the last wait, so that an update a little late finds it
 *  still moving. */
const SLACK = 1.1;

/** The segment's width, as a share of the track. */
const SEGMENT = 0.4;
/** Seconds for one segment to cross. */
const PERIOD = 1.6;
/** A segment travels the track and its own width in each period: here in its own widths, as the
 *  loop counts. Two of them stand that far apart, so that one comes in as the other goes out, and
 *  halfway both are outside the track. */
const LOOP = { k: "slide", p: PERIOD, to: [1 + 1 / SEGMENT, 0] };
const FIRST = { abs: [`${((1 - SEGMENT) / 2) * 100}%`, 0], w: `${SEGMENT * 100}%`, loop: LOOP };
const SECOND = { abs: [`${((1 - SEGMENT) / 2 - 1 - SEGMENT) * 100}%`, 0], w: `${SEGMENT * 100}%`, loop: LOOP };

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

  // The share last given, when it came, and the seconds the fill takes to it; undefined sets it.
  const last = useRef<{ share: number | undefined; at: number; seconds: number | undefined }>({ share, at: performance.now(), seconds: undefined });
  if (share !== last.current.share) {
    const before = last.current.share;
    const at = performance.now();
    const seconds = share === undefined || before === undefined || share < before ? undefined
      : share === 1 ? QUICK
      : Math.min(SLOW, Math.max(QUICK, ((at - last.current.at) / 1000) * SLACK));
    last.current = { share, at, seconds };
  }
  const { seconds } = last.current;

  return (
    // The core has no role of its own for progress yet: a group with a range (T804).
    <Track $pending={share === undefined} role="group" aria-label={label}
      range={share === undefined ? undefined : { v: Math.floor(share * 100), min: 0, max: 100 }} testID={testID}>
      {share === undefined ? <>
        <Segment key="first" style={FIRST} role="none" testID={testID && `${testID}-first`} />
        <Segment key="second" style={SECOND} role="none" testID={testID && `${testID}-second`} />
      </> : share > 0 ? (
        // A straight line as a curve of its own: the renderer then plays it as given, not as a spring.
        <Fill style={{ w: `${share * 100}%`, motion: seconds === undefined ? undefined : { d: seconds, e: [0, 0, 1, 1] } }}
          role="none" testID={testID && `${testID}-fill`} />
      ) : undefined}
    </Track>
  );
};
