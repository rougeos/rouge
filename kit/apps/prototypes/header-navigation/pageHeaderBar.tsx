// The bar at the top of a page's card (T545), which each of the header's patterns fills. It is
// the Messages header's (messages.tsx, T128, T150, T163): from the card's top, as tall as puts its
// centre on the line of the window's lights (twice the lights' centre less the card's inset, 28
// pt with the 44 pt bar), the card's own color (window-content) at 80% over a 12 pt backdrop blur,
// no line under it. So at rest it is the card's color exactly, and what scrolls under it shows
// through, blurred.
//
// Where its controls start (`placement`), put to the owner: at the card's edge, 12 pt in, as the
// Settings design's header (T372); or on the page's content column (at most 620 pt wide, centered,
// 24 pt in: pageBody.tsx), so that Back and the title stand on the edge of the panels below them.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { barMetrics, Row, TOOLBAR_INSET, useMetrics } from "@rouge-kit/components";

//
// Types.
//

export type HeaderPlacement = "card" | "column";

//
// Props.
//

interface PageHeaderBarProps {
  readonly placement: HeaderPlacement;
  readonly testID: string;
  readonly children: ReactNode;
}

//
// Style.
//

const Bar = tiwi(Row)`
  absolute
  top-0
  inset-x-0
  items-center
  justify-center
  bg-window-content/80
  backdrop-blur-[12px]
`;

const Inner = tiwi(Row)`
  items-center
  gap-1
  h-full

  ${{
    placement: {
      card: `
        grow
        px-3
      `,
      column: `
        w-full
        max-w-[620px]
        px-6
      `,
    },
  }}
`;

//
// Component.
//

export const PageHeaderBar: FC<PageHeaderBarProps> = props => {
  const { placement, testID, children } = props;
  const bar = barMetrics(useMetrics("large").height);

  return (
    <Bar role="none" testID={testID} style={{ h: 2 * (bar.lightCentre - TOOLBAR_INSET) }}>
      <Inner role="none" $placement={placement}>{children}</Inner>
    </Bar>
  );
};
