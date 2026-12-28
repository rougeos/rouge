// A window's title under its picture (T801). Where no plate says which app it is of, the app's icon
// stands before it.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Row } from "@rouge-kit/components";
import { APPS } from "../dock/dock-apps.ts";
import { DockPicture } from "../dock/dockPicture.tsx";
import { TITLE } from "./overviewLayout.ts";
import type { OpenWindow, Rect } from "./world.ts";

//
// Constants.
//

const ICON = 16;

//
// Props.
//

interface OverviewTitleProps {
  readonly window: OpenWindow;
  readonly picture: Rect;
  readonly hasIcon: boolean;
}

//
// Style.
//

const Layout = tiwi(Row)`
  absolute
  items-center
  justify-center
  gap-icon
  motion-resize
`;

const Icon = tiwi.view`
  shrink-0
`;

const Title = tiwi.text`
  min-w-0
  text-xs
  text-secondary
  truncate
`;

//
// Component.
//

export const OverviewTitle: FC<OverviewTitleProps> = props => {
  const { window, picture, hasIcon } = props;
  const [x, y, w, h] = picture;
  return (
    <Layout role="none" style={{ abs: [x, y + h + 2], w, h: TITLE - 2 }}>
      {hasIcon ? <Icon role="none" style={{ w: ICON, h: ICON }}><DockPicture of={APPS[window.app].icon} tile={ICON} /></Icon> : null}
      <Title>{window.title}</Title>
    </Layout>
  );
};
