// The Control Center (T1732, T1599): the column the clock opens at the end of the screen, a part of
// the desktop's one program (apps/shell). Its look is design/notifications.md, section 15.
//
// The compositor moves the desktop's edge and shows this surface beside it (T1731). The surface is
// there only while the column is open (useColumnSurface.ts); its content comes at the word that the
// edge is in, never at the press, and leaves at the ask to give it back. It draws no background:
// the black is the compositor's.
//
// It asks for the keyboard all the time: the compositor gives it none while the edge is away, and a
// keyboard switched with each ask could reach it after the next one.
import type { FC } from "react";
import { ShellSurface } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { ControlColumn } from "./controlColumn.tsx";
import { useColumnServices } from "./useColumnServices.ts";
import { useColumnSurface } from "./useColumnSurface.ts";
import { COLUMN_WIDTH, useDesktopEdge } from "./useDesktopEdge.ts";

//
// Style.
//

const Place = tiwi.view`
  w-[392px]
  h-full
`;

const Content = tiwi.view`
  h-full
  enter-standard-blur
  enter-delay-40
  exit-standard-blur
`;

//
// Component.
//

export const ControlCenter: FC = () => {
  const { isAvailable, isWanted, isIn, close } = useDesktopEdge();
  useColumnServices(isAvailable);
  const isShown = useColumnSurface(isWanted || isIn);

  return isAvailable && isShown ? (
    <ShellSurface name="column" level="aboveAll" edge="right" thickness={COLUMN_WIDTH} keyboard="whileShown">
      <Place role="none" appearance="dark">
        {isWanted && isIn ? (
          <Content role="none">
            <ControlColumn isTakingFocus testID="control-center" onClose={close} />
          </Content>
        ) : null}
      </Place>
    </ShellSurface>
  ) : null;
};
