// The bar at the top of a page's card (T545), which each of the header's patterns fills: from the
// card's top, as tall as the look says, over the look's material (headerMaterial.tsx). Its controls
// are centered on the toolbar's line (the window's lights', 14 pt under the card's top with the 44 pt
// bar), or in the header's own height. Messages uses the same bar, with a title alone
// (../messages/messages.tsx).
//
// Where its controls start (`placement`), put to the owner: at the card's edge, 12 pt in, as the
// Settings design's header (T372); or on the page's content column (at most 620 pt wide, centered,
// 24 pt in: pageBody.tsx), so that Back and the title stand on the edge of the panels below them.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { barMetrics, Row, TOOLBAR_INSET, useMetrics } from "@rouge-kit/components";
import type { HeaderLook } from "./headerLook.ts";
import { HeaderMaterial } from "./headerMaterial.tsx";

//
// Props.
//

interface PageHeaderBarProps {
  readonly look: HeaderLook;
  /** It starts with a button that has no fill: moved out by the room around its icon, so that the
   *  icon, not the button's box, stands on the edge. */
  readonly isStartPlain: boolean;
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
  items-start
  justify-center
`;

const Inner = tiwi(Row)`
  items-center

  ${{
    start: {
      plain: `-ms-1.5`,
      other: `gap-1`,
    },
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
  const { look, isStartPlain, testID, children } = props;
  const bar = barMetrics(useMetrics("large").height);

  return (
    <Bar role="none" testID={testID} style={{ h: look.height }}>
      <HeaderMaterial look={look} testID={`${testID}-material`} />
      <Inner role="none" $placement={look.placement} $start={isStartPlain ? "plain" : "other"} style={{ h: look.line === "toolbar" ? 2 * (bar.lightCentre - TOOLBAR_INSET) : look.height }}>{children}</Inner>
    </Bar>
  );
};
