// The other shape of look A (backSwipeWindow.tsx): a half-round tab, flat against the window's edge,
// that grows out of it with the fingers. It is a circle that the edge cuts, so its flat side is on the
// edge wherever it is. It turns to the accent when lifting would count, and goes back into the edge
// after the lift; the arrow keeps its color.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { SwipeChevron } from "./swipeChevron.tsx";
import type { Swipe, SwipeWay } from "./useSwipe.ts";

//
// Constants.
//

/** How far past the edge it rests, so that its shadow is out of sight too. */
const AWAY = 14;
/** Where the arrow is in what is seen of the tab, from the edge: it is rounder at the other side, so its
 * middle for the eye is a little nearer to the edge than half. Judged by eye. */
const MIDDLE = 0.47;

//
// Props.
//

interface SwipeTabProps {
  readonly way: SwipeWay;
  readonly swipe: Swipe;
  /** The travel at which lifting counts. */
  readonly distance: number;
  /** How far it comes out once lifting would count, in points. It is twice as high. */
  readonly width: number;
  /** The arrow's own size, in points. */
  readonly size: number;
  readonly testID: string;
}

//
// Style.
//

const Side = tiwi.view`
  absolute
  top-0
  bottom-0
  flex
  flex-col
  justify-center

  ${{
    way: {
      back: "left-0",
      forward: "right-0",
    },
  }}
`;

// What moves. It is over the content and not on the material, so it has an opaque base, as the round
// button has (swipeArrow.tsx).
const Tab = tiwi.view`
  rounded-full
  bg-surface-3
  shadow-menu
  motion-follow
`;

const Face = tiwi.view`
  flex
  items-center
  justify-center
  w-full
  h-full
  rounded-full
  overflow-hidden
  bg-material-control-on-pressed
  dark:bg-material-control
  text-primary
  motion-follow

  ${{
    armed: `
      bg-accent
      dark:bg-accent
    `,
  }}
`;

const Arrow = tiwi.view`
  motion-follow
`;

//
// Component.
//

export const SwipeTab: FC<SwipeTabProps> = props => {
  const { way, swipe, distance, width, size, testID } = props;
  const travel = swipe.way === way ? swipe.travel : 0;
  const isArmed = swipe.way === way && swipe.isArmed;
  const out = width * Math.min(1, travel / distance);
  // From its own edge: at rest it is just outside it.
  const off = way * (2 * width - (travel === 0 ? -AWAY : out));
  // The middle of what is seen of it for the eye, from the circle's own: nearer to the flat side.
  const middle = -way * (width - (1 - MIDDLE) * out);

  return (
    <Side role="none" $way={way < 0 ? "back" : "forward"}>
      <Tab role="none" style={{ w: 2 * width, h: 2 * width, off: [off, 0] }} testID={testID}>
        <Face role="none" $armed={isArmed} testID={`${testID}-face`}>
          <Arrow role="none" style={{ off: [middle, 0] }} testID={`${testID}-arrow`}>
            <SwipeChevron way={way} size={size} />
          </Arrow>
        </Face>
      </Tab>
    </Side>
  );
};
