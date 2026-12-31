// A window's title for a frame the compositor draws (docs/painter.md), over a clear ground (the
// compositor puts it over the bar). The piece is the bar's room for a title, from after the window's
// controls to as far from the bar's end as the first control is from its start, and the title stands
// in it by the window frame's own rule (WindowTitleRow).
import { TITLE_BALANCE, WindowTitleRow } from "@rouge-kit/components";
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
`;

//
// Component.
//

export const TitlePiece: FC<TitlePieceProps> = props => {
  const { title, isActive } = props;

  return (
    <Layout>
      <WindowTitleRow title={title} balance={TITLE_BALANCE} controls="start" isInactive={!isActive} />
    </Layout>
  );
};
