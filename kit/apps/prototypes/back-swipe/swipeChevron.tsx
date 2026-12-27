// The arrow in both shapes of look A (swipeArrow.tsx, swipeTab.tsx): centered for the eye and not by its
// box. It is a point at one side and open at the other, so in the exact middle of a circle it looks too
// far to its open side. It is moved a little toward where it points.
import type { FC } from "react";
import { chevronLeft, chevronRight } from "@rouge-kit/icons";
import { Icon } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import type { SwipeWay } from "./useSwipe.ts";

//
// Constants.
//

/** How far it is moved, as a part of its size: 1.5 points at 28. Judged by eye. */
const TOWARD_POINT = 1.5 / 28;

//
// Props.
//

interface SwipeChevronProps {
  readonly way: SwipeWay;
  /** Its size, in points. */
  readonly size: number;
}

//
// Style.
//

const Moved = tiwi.view`
  shrink-0
`;

//
// Component.
//

export const SwipeChevron: FC<SwipeChevronProps> = props => {
  const { way, size } = props;

  return (
    <Moved role="none" style={{ off: [way * size * TOWARD_POINT, 0] }}>
      <Icon icon={way < 0 ? chevronLeft : chevronRight} size={size} />
    </Moved>
  );
};
