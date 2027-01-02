// The mark at a tab's end while something works in it (T3159): a dot that dims and comes back, then
// rests. It moves for about 1.2 s of every 5, so that a window left alone does not draw all the time. All
// of them go by the computer's clock, so several move as one. With Reduce Motion it is a still dot.
import { useEffect, useState, type FC } from "react";
import { Spinner } from "@rouge-kit/components";
import { controller, useIsMotionReduced } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

/** The two looks to choose from in the design round. One goes, and this with it, once it is settled. */
export type BusyLook = "dot" | "ring";

//
// Constants.
//

const PERIOD_MS = 5000;
// As long as Dot's transition.
const DIM_MS = 600;

export const useBusyLook = controller(function useBusyLook(): BusyLook {
  return "dot";
});

//
// Props.
//

interface BusyMarkProps {
  readonly testID?: string;
}

//
// Style.
//

const Dot = tiwi.view`
  size-1.5
  rounded-full
  bg-accent
  transition
  duration-600
  ease-in-out

  ${{
    dimmed: `opacity-30`,
  }}
`;

//
// Component.
//

export const BusyMark: FC<BusyMarkProps> = props => {
  const { testID } = props;
  const look = useBusyLook();
  const isMotionReduced = useIsMotionReduced();
  const [isDimmed, setDimmed] = useState(false);
  const isMoving = look === "dot" && !isMotionReduced;

  useEffect(() => {
    if (!isMoving) {
      return;
    }
    let timer: ReturnType<typeof setTimeout>;
    const wait = () => {
      const at = Date.now() % PERIOD_MS;
      timer = setTimeout(() => {
        setDimmed(Date.now() % PERIOD_MS < DIM_MS);
        wait();
      }, (at < DIM_MS ? DIM_MS : PERIOD_MS) - at);
    };
    wait();
    return () => {
      clearTimeout(timer);
      setDimmed(false);
    };
  }, [isMoving]);

  return look === "ring"
    ? <Spinner size={12} isImmediate isDecorative isStill={isMotionReduced} testID={testID} />
    : <Dot role="none" $dimmed={isDimmed} testID={testID} />;
};
