// The arrow of looks A and C (backSwipeWindow.tsx). `disc`: a round button in the look of a button on
// our material, that comes in from the window's edge and fills when lifting would count. `bare`: the
// arrow alone, in the gap the page leaves.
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
  readonly kind: "disc" | "bare";
  readonly swipe: Swipe;
  /** The travel at which lifting counts. */
  readonly distance: number;
  /** How wide the gap is that a bare arrow is in the middle of. */
  readonly gap: number;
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
const Shape = tiwi.view`
  h-10
  motion-follow

  ${{
    kind: {
      disc: `
        w-10
        rounded-full
        bg-surface-3
        shadow-menu
      `,
      bare: "",
    },
  }}
`;

const Face = tiwi.view`
  flex
  items-center
  justify-center
  w-full
  h-full
  rounded-full
  motion-follow

  ${{
    kind: {
      disc: `
        bg-material-control
        text-primary
      `,
      bare: "text-tertiary",
    },
    armed: {
      disc: `
        bg-accent
        text-accent-ink
      `,
      bare: "text-primary",
    },
  }}
`;

//
// Component.
//

export const SwipeArrow: FC<SwipeArrowProps> = props => {
  const { way, kind, swipe, distance, gap } = props;
  const travel = swipe.way === way ? swipe.travel : 0;
  const isArmed = swipe.way === way && swipe.isArmed;
  const past = Math.max(0, travel - distance);
  const inside = (DISC + INSET) * Math.min(1, travel / distance) + FARTHER * (1 - Math.exp(-past / 80));
  // From its own edge: the disc starts just outside it, the bare arrow's box is the gap itself.
  const off = kind === "disc" ? -way * (inside - DISC) : 0;
  const style = kind === "disc" ? { off: [travel === 0 ? way * (DISC + INSET) : off, 0] } : { w: gap };

  return (
    <Side role="none" $way={way < 0 ? "back" : "forward"}>
      <Shape role="none" $kind={kind} style={style}>
        <Face role="none" $kind={kind} $armed={isArmed ? kind : undefined}>
          <Icon icon={way < 0 ? chevronLeft : chevronRight} size={kind === "disc" ? 20 : 22} />
        </Face>
      </Shape>
    </Side>
  );
};
