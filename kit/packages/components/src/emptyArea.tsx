// What a list and a table draw in place of their rows: its content in the middle of the room they
// would fill. With `shouldBounce` the room is a scrolling area, as the rows are, so that a drag
// stretches it and springs it back (docs/scrolling.md, "Bounce when it fits").
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

export interface EmptyAreaProps {
  readonly shouldBounce: boolean;
  readonly children: ReactNode;
}

//
// Style.
//

// Its element is given no role: a scroll area of role `none` takes no drag (T2778).
const Scroller = tiwi.scroll`
  grow
  min-h-0
  w-full
  bounce-always-y
`;

const Layout = tiwi.view`
  grow
  items-center
  justify-center
`;

//
// Component.
//

export const EmptyArea: FC<EmptyAreaProps> = props => {
  const { shouldBounce, children } = props;

  if (!shouldBounce) {
    return <Layout role="none">{children}</Layout>;
  }
  return (
    <Scroller>
      <Layout role="none">{children}</Layout>
    </Scroller>
  );
};
