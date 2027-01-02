// Where a search result led: brought into view, and given the keyboard where it has a control, so
// that Return on a result ends on the setting itself and a screen reader says it.
import { useLayoutEffect, useRef, type FC, type ReactNode } from "react";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface MarkedSpotProps {
  readonly isMarked: boolean;
  readonly children: ReactNode;
}

//
// Style.
//

const Spot = tiwi.view`
  flex
  flex-col
  w-full
`;

//
// Component.
//

export const MarkedSpot: FC<MarkedSpotProps> = props => {
  const { isMarked, children } = props;
  const spot = useRef<HostNode>(null);

  useLayoutEffect(() => {
    if (isMarked && spot.current) {
      native.reveal(spot.current);
      void native.focusFirst(spot);
    }
  }, [isMarked]);

  return <Spot ref={spot} role="none">{children}</Spot>;
};
