// A window's title, as the window frame shows it in its bar (windowFrame.tsx) and as the desktop's
// painter paints it for the compositor's frames (desktop/apps/shell-painter): one line, semibold, faded at
// its end when it does not fit, dimmer when the window is inactive.
import { tiwi } from "@rouge-kit/style";
import type { FC } from "react";
import { useOnMaterial } from "./material-context.ts";
import type { Text } from "@rouge-kit/intl";

//
// Props.
//

export interface WindowTitleProps {
  readonly title: Text;
  readonly isInactive?: boolean;
  /** Of the text itself. */
  readonly testID?: string;
}

//
// Style.
//

const Title = tiwi.text`
  text-xs
  font-semibold
  text-primary
  truncate-fade
  min-w-0
  shrink

  ${{
    inactive: {
      chrome: "text-secondary",
      material: "text-secondary-material",
    },
  }}
`;

//
// Component.
//

export const WindowTitle: FC<WindowTitleProps> = props => {
  const { title, isInactive, testID } = props;
  const isOnMaterial = useOnMaterial();

  return <Title $inactive={!isInactive ? undefined : isOnMaterial ? "material" : "chrome"} testID={testID}>{title}</Title>;
};
