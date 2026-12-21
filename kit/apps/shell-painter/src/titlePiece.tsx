// A window's title for a frame the compositor draws (docs/painter.md): the window frame's own
// title (WindowTitle), centered in the width the compositor gives it and cut with an ellipsis when
// it does not fit, over a clear ground (the compositor puts it over the bar).
import { WindowTitle } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import type { FC } from "react";

//
// Props.
//

interface TitlePieceProps {
  readonly title: string;
  readonly isActive: boolean;
}

//
// Style.
//

const Layout = tiwi.view`
  flex-row
  w-full
  h-full
  items-center
  justify-center
`;

//
// Component.
//

export const TitlePiece: FC<TitlePieceProps> = props => {
  const { title, isActive } = props;

  return (
    <Layout>
      <WindowTitle title={title} isInactive={!isActive} />
    </Layout>
  );
};
