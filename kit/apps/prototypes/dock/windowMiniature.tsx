// A minimized window's picture in the dock (T780), with its app's icon at the corner. On the real
// desktop it is the window's own picture, which the compositor has. A page that has one gives it
// (miniatures-context.ts), and it is where the window that travels to it ends, to the point; for the
// others a drawing of the window's parts at its proportions stands in.
import { useContext, useState, type FC } from "react";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { DockApp } from "./dock-apps.ts";
import { DockPicture } from "./dockPicture.tsx";
import { MiniaturesContext } from "./miniatures-context.ts";

//
// Constants.
//

/** The lines drawn in the content, as shares of its width. */
const LINES = [0.62, 0.84, 0.48, 0.74, 0.56];

//
// Props.
//

interface WindowMiniatureProps {
  readonly windowId: string;
  readonly app: DockApp;
  /** The window's size on the desktop. */
  readonly size: readonly [number, number];
  readonly tile: number;
  /** Its window is on its way here now; not so for one that was in the dock when the dock came. */
  readonly isArriving: boolean;
}

//
// Style.
//

// It appears as the window arrives under it and the dock has made room.
const Layout = tiwi.view`
  absolute
  inset-0

  ${{
    entering: {
      no: "",
      yes: "motion-appear enter-scale enter-delay-250",
    },
  }}
`;

const Frame = tiwi.view`
  absolute
  flex
  flex-row
  overflow-hidden
  rounded-[3px]
  bg-[#dedede]
  dark:bg-[#2c2c2c]
  border-hairline
  border-line-3
  shadow-xs
`;

const Card = tiwi.view`
  absolute
  flex
  flex-col
  justify-center
  gap-[2px]
  px-[3px]
  rounded-[2px]
  bg-surface-1
`;

const Line = tiwi.view`
  h-[1.5px]
  rounded-full
  bg-line-2
`;

// Leaving the picture as it is and moving nothing: its window arrives in this very frame.
const Own = tiwi.view`
  absolute
  inset-0

  ${{
    shown: {
      no: "opacity-0",
      yes: "",
      appears: "motion-appear enter-scale",
    },
  }}
`;

const Light = tiwi(Image)`
  absolute
  dark:opacity-0
`;

const Dark = tiwi(Image)`
  absolute
  opacity-0
  dark:opacity-100
`;

const Corner = tiwi.view`
  absolute

  ${{
    entering: {
      no: "",
      yes: "motion-appear enter-scale",
    },
  }}
`;

//
// Component.
//

export const WindowMiniature: FC<WindowMiniatureProps> = props => {
  const { windowId, app, size, tile, isArriving } = props;
  const own = useContext(MiniaturesContext)[windowId];
  const [isEntering] = useState(isArriving);
  const height = Math.min(tile, (tile * size[1]) / size[0]);
  const badge = Math.round(tile * 0.42);

  if (own) {
    const aside = own.margin * tile;
    const place = { abs: [-aside, (tile - height) / 2 - aside] as [number, number], w: tile + 2 * aside, h: height + 2 * aside };
    return (
      <Own role="none" $shown={own.isAppearing ? "appears" : own.isHere ? "yes" : "no"}>
        <Light source={{ pixels: own.light }} fit="fill" isDecorative style={place} />
        <Dark source={{ pixels: own.dark }} fit="fill" isDecorative style={place} />
        {own.isHere ? <Corner role="none" $entering={isEntering ? "yes" : "no"} style={{ abs: [tile - badge + 3, tile - badge + 1], w: badge, h: badge }}><DockPicture path={app.icon} tile={badge} /></Corner> : undefined}
      </Own>
    );
  }

  return (
    <Layout role="none" $entering={isEntering ? "yes" : "no"}>
      <Frame role="none" style={{ abs: [0, (tile - height) / 2], w: tile, h: height }}>
        <Card role="none" style={{ abs: [tile * 0.27, 1.5], w: tile * 0.73 - 2, h: height - 3.5 }}>
          {LINES.map((share, i) => <Line key={i} role="none" style={{ w: (tile * 0.73 - 8) * share }} />)}
        </Card>
      </Frame>
      <Corner role="none" style={{ abs: [tile - badge + 3, tile - badge + 1], w: badge, h: badge }}><DockPicture path={app.icon} tile={badge} /></Corner>
    </Layout>
  );
};
