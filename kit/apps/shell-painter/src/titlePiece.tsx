// A window's title for a frame the compositor draws (docs/painter.md), over a clear ground (the
// compositor puts it over the bar). The piece is the room from after the window's controls to 12
// points before the bar's end, and the title stands in it by the window frame's own rule
// (WindowTitleRow).
import { WindowTitleRow } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import type { FC } from "react";

//
// Constants.
//

// What the bar keeps free before the piece, over what it keeps after it: the compositor's
// TITLE_INSET less its TITLE_END (decorations.rs).
const BALANCE = 60;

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
      <WindowTitleRow title={title} balance={BALANCE} controls="start" isInactive={!isActive} />
    </Layout>
  );
};
