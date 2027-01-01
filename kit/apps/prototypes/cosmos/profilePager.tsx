// The sidebar's pages, one a profile. Two fingers swiped sideways bring the next one: the pages
// follow the fingers, and on the lift go on or go back. A stroke that starts up or down scrolls the
// list, as anywhere.
import { useState, type FC, type ReactNode } from "react";
import { Column, Row } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

/** The share of the width that a swipe must pass to change the page. */
const TURN = 0.3;

//
// Props.
//

interface ProfilePagerProps {
  readonly index: number;
  readonly width: number;
  /** One page a profile, in their order. */
  readonly pages: readonly ReactNode[];
  readonly onStep: (by: -1 | 1) => void;
}

//
// Style.
//

const View = tiwi(Column)`
  flex-1
  min-h-0
  overflow-hidden
`;

const Strip = tiwi(Row)`
  flex-1
  min-h-0

  ${{
    settling: `motion-follow`,
  }}
`;

const Page = tiwi(Column)`
  shrink-0
  min-h-0
`;

//
// Component.
//

export const ProfilePager: FC<ProfilePagerProps> = props => {
  const { index, width, pages, onStep } = props;
  const [drag, setDrag] = useState<number>();
  // Past the first and the last page the fingers pull at a third of their travel.
  const held = (dx: number) => (dx > 0 ? index === 0 : index === pages.length - 1) ? dx / 3 : dx;

  return (
    <View
      role="none"
      testID="cosmos-profiles"
      onSwipe={event => {
        if (event.phase !== "up") {
          setDrag(held(event.dx));
          return;
        }
        setDrag(undefined);
        if (Math.abs(event.dx) > width * TURN) {
          onStep(event.dx > 0 ? -1 : 1);
        }
      }}
    >
      <Strip role="none" $settling={drag === undefined} style={{ w: width * pages.length, ml: (drag ?? 0) - index * width }}>
        {pages.map((page, i) => (
          <Page key={i} role="none" style={{ w: width }} inert={i !== index}>{page}</Page>
        ))}
      </Strip>
    </View>
  );
};
