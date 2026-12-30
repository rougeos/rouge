// A minimized window's small picture (T2393): the window as it was last seen, whole and at its own
// proportions, with its app's icon at the corner, which comes as the window arrives. The compositor has the picture and draws it here; the dock
// knows its size and no more.
import type { FC } from "react";
import { AppIcon } from "@rouge-kit/components";
import { useLocale } from "@rouge-kit/intl";
import { Image } from "@rouge-kit/react";
import { WindowPicturePlace } from "@rouge-kit/react/window-picture";
import { tiwi } from "@rouge-kit/style";
import type { AppIconFile } from "@rouge-kit/system";
import { DRAWN } from "./dockGeometry.ts";
import { useWindowStandIn } from "./useWindowStandIn.ts";

//
// Props.
//

interface WindowPictureProps {
  readonly window: number;
  /** The picture's width and height, in pixels. */
  readonly size: readonly [number, number];
  /** The app's. */
  readonly icon: AppIconFile | undefined;
  readonly tile: number;
  /** The pointer is pressed on it, and on it still. */
  readonly isHeld: boolean;
  /** The window is still on its way here: the icon comes once it is near. */
  readonly isComing: boolean;
  readonly testID: string;
}

//
// Style.
//

const Frame = tiwi.view`
  absolute
  rounded-[3px]
  corner-continuous
  border-hairline
  border-line-3
  shadow-xs
`;

// Within the frame's line.
const Place = tiwi(WindowPicturePlace)`
  absolute
  inset-0
  rounded-[3px]
  corner-continuous
`;

const Badge = tiwi.view`
  absolute
  motion-appear

  ${{
    shown: {
      no: "opacity-0",
      yes: "",
    },
  }}
`;

/** As the dock's pictures fade (dockItem.tsx, `Press`). */
const PRESSED = 0.5;

//
// Component.
//

export const WindowPicture: FC<WindowPictureProps> = props => {
  const { window, size: [w, h], icon, tile, isHeld, isComing, testID } = props;
  const { direction } = useLocale();
  const { standIn } = useWindowStandIn(window);

  const share = tile / Math.max(w, h);
  const [width, height] = [Math.max(Math.round(w * share), 2), Math.max(Math.round(h * share), 2)];
  const [start, top] = [Math.floor((tile - width) / 2), Math.floor((tile - height) / 2)];

  // The icon's file has a margin of its own.
  const badge = Math.round(tile * 0.42);
  const side = badge * DRAWN;
  const [badgeStart, badgeTop] = [tile - badge + 3 - (side - badge) / 2, tile - badge + 1 - (side - badge) / 2];
  // The icon's tile and its shadow, from inside the frame's line. Not the file's whole square: while the bar
  // grows it paints its background there too.
  const [x, y, cut] = [tile - badge - start, tile - badge - top - 2, badge + 4];
  const front = [direction === "rtl" ? width - 2 - x - cut : x, y, cut, cut, badge / 4 + 2] as const;

  return (
    <>
      <Frame role="none" style={{ abs: [start, top], w: width, h: height }}>
        <Place window={window} front={front} fade={isHeld ? PRESSED : 0} testID={testID} />
        {standIn ? <Image source={{ pixels: standIn }} isDecorative style={{ w: width, h: height }} /> : undefined}
      </Frame>
      <Badge role="none" $shown={isComing ? "no" : "yes"} style={{ abs: [badgeStart, badgeTop], w: side, h: side }}><AppIcon icon={icon} size={side} /></Badge>
    </>
  );
};
