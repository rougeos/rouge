// A window's title under its picture (T801). Where no plate says which app it is of, the app's icon
// stands before it. It is over the windows, whose shadows would dim it.
import { useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Row } from "@rouge-kit/components";
import { APPS } from "../dock/dock-apps.ts";
import { DockPicture } from "../dock/dockPicture.tsx";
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
  readonly rect: Rect;
  readonly hasIcon: boolean;
  /** It came just now, and not with the prototype. */
  readonly isNew: boolean;
}

//
// Style.
//

const Place = tiwi.view`
  absolute
  motion-resize
`;

const Layout = tiwi(Row)`
  items-center
  justify-center
  gap-icon
  ${{
    entering: "enter-standard",
  }}
`;

const Icon = tiwi.view`
  shrink-0
`;

const Title = tiwi.text`
  min-w-0
  text-xs
  text-primary
  truncate
`;

//
// Component.
//

export const OverviewTitle: FC<OverviewTitleProps> = props => {
  const { window, rect, hasIcon, isNew } = props;
  const [isEntering] = useState(isNew);
  const [x, y, w, h] = rect;
  return (
    <Place role="group" aria-label={window.title} style={{ abs: [x, y], w, h }}>
      <Layout role="none" $entering={isEntering} style={{ h }}>
        {hasIcon ? <Icon role="none" style={{ w: ICON, h: ICON }}><DockPicture of={APPS[window.app].icon} tile={ICON} /></Icon> : null}
        <Title>{window.title}</Title>
      </Layout>
    </Place>
  );
};
