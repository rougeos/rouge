// One of the three controls of a frame the compositor draws (docs/painter.md), in the look asked:
// the window frame's own control (WindowControl), centered in the square the compositor gives it.
// Hover shows the glyph; the compositor sends hover for the whole group when the pointer is over
// any of them, as the window frame does.
import { WindowControl } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import type { FC } from "react";

//
// Props.
//

interface ButtonPieceProps {
  readonly button: "close" | "minimize" | "zoom";
  readonly look: "normal" | "hover" | "pressed" | "inactive";
}

//
// Style.
//

const Layout = tiwi.view`
  w-full
  h-full
  items-center
  justify-center
`;

//
// Component.
//

export const ButtonPiece: FC<ButtonPieceProps> = props => {
  const { button, look } = props;

  return (
    <Layout>
      <WindowControl kind={button} isOff={look === "inactive"} hasGlyph={look === "hover" || look === "pressed"} isPressed={look === "pressed"} />
    </Layout>
  );
};
