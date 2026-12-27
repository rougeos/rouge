// A window's title for a frame the compositor draws (docs/painter.md): the window frame's own
// title (WindowTitle), over a clear ground (the compositor puts it over the bar). The piece is the
// room from after the window's controls to 12 points before the bar's end, and the title stands in
// it as in the window frame (windowFrame.tsx, ControlsBalance): centered in the window while it
// fits so, then moved toward the end, and only then cut, faded.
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
`;

const Spacer = tiwi.view`
  flex-1
  min-w-0
`;

// Not shrunk beside the balance, which gives up all its room before the title loses any.
const Room = tiwi.view`
  shrink-0
  max-w-full
`;

// As much as the controls take more than the end of the bar keeps free: the compositor's
// TITLE_INSET less its TITLE_END (decorations.rs).
const ControlsBalance = tiwi.view`
  w-[60px]
  shrink
  min-w-0
`;

//
// Component.
//

export const TitlePiece: FC<TitlePieceProps> = props => {
  const { title, isActive } = props;

  return (
    <Layout>
      <Spacer />
      <Room>
        <WindowTitle title={title} isInactive={!isActive} />
      </Room>
      <ControlsBalance />
      <Spacer />
    </Layout>
  );
};
