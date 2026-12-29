// An app in the overview (T801): the plate that holds its windows, with its icon and name at the top,
// or the foot of its column, with the two in the middle.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Row } from "@rouge-kit/components";
import { APPS, type AppId } from "../dock/dock-apps.ts";
import { DockPicture } from "../dock/dockPicture.tsx";
import { HEAD } from "./overviewLayout.ts";
import type { Rect } from "./world.ts";

//
// Constants.
//

const ICON = 20;

//
// Props.
//

interface OverviewGroupProps {
  readonly app: AppId;
  readonly rect: Rect;
  readonly form: "plate" | "foot";
}

//
// Style.
//

const Layout = tiwi.view`
  absolute
  rounded-2xl
  corner-continuous
  motion-resize

  ${{
    form: {
      plate: "bg-fill-2",
      foot: "",
    },
  }}
`;

const Name = tiwi(Row)`
  items-center
  gap-controls

  ${{
    form: {
      plate: "px-3",
      foot: "justify-center",
    },
  }}
`;

const Icon = tiwi.view`
  shrink-0
`;

const Label = tiwi.text`
  min-w-0
  text-xs
  font-semibold
  text-primary
  truncate
`;

//
// Component.
//

export const OverviewGroup: FC<OverviewGroupProps> = props => {
  const { app, rect, form } = props;
  const { name, icon } = APPS[app];
  return (
    <Layout role="group" aria-label={name} $form={form} testID={`overview-group-${app}`} style={{ abs: [rect[0], rect[1]], w: rect[2], h: rect[3] }}>
      <Name role="none" $form={form} style={{ h: form === "plate" ? HEAD : rect[3] }}>
        <Icon role="none" style={{ w: ICON, h: ICON }}><DockPicture of={icon} tile={ICON} /></Icon>
        <Label>{name}</Label>
      </Name>
    </Layout>
  );
};
