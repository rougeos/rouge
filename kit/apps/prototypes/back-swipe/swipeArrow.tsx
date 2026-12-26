// The arrow of look A (backSwipeWindow.tsx): a round button in the look of a button on our material,
// that comes in from the window's edge. It turns to the accent when lifting would count; the arrow
// itself keeps its color.
import type { FC } from "react";
import { chevronLeft, chevronRight } from "@rouge-kit/icons";
import { Icon } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import type { Swipe, SwipeWay } from "./useSwipe.ts";

//
// Constants.
//

const DISC = 40;
/** Where the disc is once lifting would count, from the window's edge. */
const INSET = 14;
/** How much farther it goes, ever slower, as the fingers go on. */
const FARTHER = 12;

//
// Props.
//

interface SwipeArrowProps {
  readonly way: SwipeWay;
  readonly swipe: Swipe;
  /** The travel at which lifting counts. */
  readonly distance: number;
  /** The arrow's own size in the button, in points. */
  readonly size: number;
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

// What moves. The disc is over the content and not on the material, so it has an opaque base: the
// color of a button on the material lets what is under it through in dark.
const Disc = tiwi.view`
  w-10
  h-10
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
  bg-material-control
  text-primary
  motion-follow

  ${{
    armed: "bg-accent",
  }}
`;

//
// Component.
//

export const SwipeArrow: FC<SwipeArrowProps> = props => {
  const { way, swipe, distance, size } = props;
  const travel = swipe.way === way ? swipe.travel : 0;
  const isArmed = swipe.way === way && swipe.isArmed;
  const past = Math.max(0, travel - distance);
  const inside = (DISC + INSET) * Math.min(1, travel / distance) + FARTHER * (1 - Math.exp(-past / 80));
  // From its own edge: at rest it is just outside it.
  const off = travel === 0 ? way * (DISC + INSET) : -way * (inside - DISC);

  return (
    <Side role="none" $way={way < 0 ? "back" : "forward"}>
      <Disc role="none" style={{ off: [off, 0] }}>
        <Face role="none" $armed={isArmed}>
          <Icon icon={way < 0 ? chevronLeft : chevronRight} size={size} />
        </Face>
      </Disc>
    </Side>
  );
};
