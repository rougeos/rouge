// A window's title, as the window frame shows it in its bar (windowFrame.tsx) and as the desktop's
// painter paints it for the compositor's frames (apps/shell-painter): one line, semibold, cut with
// an ellipsis when it does not fit, dimmer when the window is inactive.
import { tiwi } from "@rouge-kit/style";
import { useContext, type FC } from "react";
import type { Text } from "@rouge-kit/intl";
import { TextSizesContext } from "./scale.ts";

//
// Props.
//

export interface WindowTitleProps {
  readonly title: Text;
  readonly isInactive?: boolean;
}

//
// Style.
//

const Title = tiwi.text`
  font-semibold
  text-primary
  truncate
  min-w-0
  shrink

  ${{
    textSize: {
      xs: "text-xs",
      sm: "text-sm",
    },
    inactive: "text-tertiary",
  }}
`;

//
// Component.
//

export const WindowTitle: FC<WindowTitleProps> = props => {
  const { title, isInactive } = props;
  // T1601's compare only.
  const textSize = useContext(TextSizesContext) === "sidebar14" ? "sm" : "xs";

  return <Title $textSize={textSize} $inactive={isInactive}>{title}</Title>;
};
