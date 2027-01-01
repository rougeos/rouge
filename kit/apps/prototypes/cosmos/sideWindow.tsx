// A window whose sidebar reaches its top: no bar, so that the page has the window's whole height.
// The window's three controls stand in the sidebar's first row (sideTop.tsx). The library's
// WindowFrame always draws a bar over its content, so the frame is drawn here, as WindowFrame draws
// a unified one and WindowContent its card.
import type { FC, ReactNode } from "react";
import { Column, Row } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface SideWindowProps {
  readonly title: Text;
  readonly sidebar: ReactNode;
  readonly width: number;
  readonly height: number;
  readonly testID: string;
  readonly children: ReactNode;
}

//
// Style.
//

const Shadow = tiwi.view`
  rounded-window
  corner-continuous
  shadow-window
`;

const Frame = tiwi(Row)`
  w-full
  h-full
  overflow-hidden
  rounded-window
  corner-continuous
  ring-[0.5px]
  ring-window-rim
  bg-chrome
`;

const Card = tiwi(Column)`
  flex-1
  min-h-0
  my-2
  me-2
  overflow-hidden
  rounded-window-card
  corner-continuous
  bg-window-content
  ring-[0.5px]
  ring-line-1
`;

//
// Component.
//

export const SideWindow: FC<SideWindowProps> = props => {
  const { title, sidebar, width, height, testID, children } = props;

  return (
    <Shadow style={{ w: width, h: height }}>
      <Frame role="window" aria-label={title} testID={testID}>
        {sidebar}
        <Card role="none">{children}</Card>
      </Frame>
    </Shadow>
  );
};
