// A window's title, as the window frame shows it in its bar (windowFrame.tsx) and as the desktop's
// painter paints it for the compositor's frames (apps/shell-painter): one line, semibold, cut with
// an ellipsis when it does not fit, dimmer when the window is inactive.
import { tiwi } from "@rouge-kit/style";
import { useContext, type FC } from "react";
import type { Text } from "@rouge-kit/intl";
import { TitleTrialContext } from "./title-trial.ts";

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
  text-xs
  font-semibold
  text-primary
  truncate
  min-w-0
  shrink

  ${{
    trial: {
      size13: "text-[13px] leading-[16px]",
      size14: "text-[14px] leading-[17px]",
      size15: "text-[15px] leading-[18px]",
    },
    inactive: "text-tertiary",
  }}
`;

//
// Component.
//

export const WindowTitle: FC<WindowTitleProps> = props => {
  const { title, isInactive } = props;

  // T1611's compare only.
  const trial = useContext(TitleTrialContext);

  return <Title $trial={trial && `size${trial.size}`} $inactive={isInactive}>{title}</Title>;
};
