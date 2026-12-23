// The bar at the top of a page's card (T545), which each of the header's patterns fills: from the
// card's top, as tall as the look says, its controls centered in it over the look's material
// (headerMaterial.tsx).
//
// Where its controls start (`placement`), put to the owner: at the card's edge, 12 pt in, as the
// Settings design's header (T372); or on the page's content column (at most 620 pt wide, centered,
// 24 pt in: pageBody.tsx), so that Back and the title stand on the edge of the panels below them.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { Row } from "@rouge-kit/components";
import type { HeaderLook } from "./headerLook.ts";
import { HeaderMaterial } from "./headerMaterial.tsx";

//
// Props.
//

interface PageHeaderBarProps {
  readonly look: HeaderLook;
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
  const { look, testID, children } = props;

  return (
    <Bar role="none" testID={testID} style={{ h: look.height }}>
      <HeaderMaterial look={look} testID={`${testID}-material`} />
      <Inner role="none" $placement={look.placement}>{children}</Inner>
    </Bar>
  );
};
