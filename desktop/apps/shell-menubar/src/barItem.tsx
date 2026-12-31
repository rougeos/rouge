// What presses in the bar (T2768): as tall as the bar, and as wide as its pressed shape and its share of the bar
// beside it, so that a press anywhere from the screen's top edge to the bar's lower edge is an item's,
// and none falls between two of a row. The shape is drawn inside, where the bar's items have always had it
// (T2745): the press, the open menu and the keyboard's ring show on it alone.
//
// Under a Menu or a MenuBar it takes what every pressable control takes (PressableContext). Its menu opens
// under the shape, whose key is the item's and `-shape` (`anchor`, `anchorOf`).
import { useContext, type FC, type ReactNode } from "react";
import { Pressable, PressableContext, Row, useForced } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { BarIconTrialContext } from "./barIconTrial.ts";
import { BarHeightContext } from "./barShape.ts";

//
// Types.
//

/** What the shape looks like, and so how much bar beside it is its item's: a status glyph, the system menu's
 *  mark, an app's menu title, the clock, the tile of an app's icon, the icons of the apps that do not answer,
 *  the count of the other apps, what plays
 *  (with and without the camera housing), and a button of a message in the bar. */
export type BarItemLook = "status" | "mark" | "title" | "clock" | "tile" | "apps" | "count" | "playing" | "housing" | "action";

//
// Props.
//

interface BarItemProps {
  readonly look: BarItemLook;
  /** Its accessible name. */
  readonly label: Text;
  readonly description?: Text;
  readonly popup?: "dialog";
  /** What it opens is open. A menu says so by itself. */
  readonly isOpen?: boolean;
  /** Drawn at the secondary ink. */
  readonly isFaint?: boolean;
  readonly testID?: string;
  readonly children: ReactNode;
  readonly onPress?: () => void;
}

//
// Style.
//

// The bar's whole height (given as it is drawn: a camera housing makes it taller), and what lies between the shape and its neighbor's: half on each side in
// the status, and all of it after a title, whose 2 pt have no half on the set. The first item and the last,
// the system menu's mark and the clock, also take the 8 pt to the screen's edge, its corners included (T2768).
const Target = tiwi(Pressable)`
  flex
  flex-row
  items-center
  justify-center
  group
  outline-none

  ${{
    look: {
      status: `px-0.5`,
      mark: `
        ps-2
        pe-0.5
      `,
      title: `pe-0.5`,
      clock: `
        ps-0.5
        pe-2
      `,
      tile: `px-0.5`,
      apps: `px-0.5`,
      count: `px-0.5`,
      playing: ``,
      housing: ``,
      action: `px-1`,
    },
  }}
`;

const Shape = tiwi(Row)`
  items-center
  h-6
  rounded-md
  corner-continuous
  group-focus-visible:ring-2
  group-focus-visible:ring-focus-ring

  ${{
    look: {
      status: `
        px-1
        group-active:bg-white/12
      `,
      mark: `px-2`,
      title: `
        px-2
        max-w-[200px]
        overflow-hidden
        group-active:bg-white/12
      `,
      clock: `
        px-2
        group-active:bg-white/12
      `,
      tile: `
        relative
        justify-center
        w-[22px]
        h-[22px]
        bg-white/14
        group-active:bg-white/28
      `,
      apps: `
        gap-1.5
        px-1.5
        group-active:bg-white/12
      `,
      count: `
        relative
        justify-center
        h-[22px]
        px-1
        group-active:bg-white/12
      `,
      playing: `
        gap-2
        h-[22px]
        px-2
        group-active:bg-white/12
      `,
      housing: `px-2`,
      action: `
        h-5
        px-2
        rounded-full
        bg-white/15
        group-active:bg-white/30
      `,
    },
    ink: {
      full: `text-white/90`,
      secondary: `text-white/58`,
    },
    openLook: {
      light: `bg-white/12`,
      mark: `bg-white/20`,
      tile: `bg-white/28`,
    },
  }}
`;

//
// Component.
//

export const BarItem: FC<BarItemProps> = props => {
  const { look, label, description, popup, isOpen, isFaint, testID, children, onPress } = props;
  const given = useContext(PressableContext);
  const height = useContext(BarHeightContext);
  const key = given?.testID ?? testID;
  const forced = useForced(undefined, key);
  // Preview only (T2979): an app's tile keeps 3 pt around its icon, up to the other shapes' 24.
  const side = useContext(BarIconTrialContext);
  const tile = side === undefined || look !== "tile" ? undefined : Math.min(side + 6, 24);
  const isShownOpen = !!isOpen || !!given?.isOpen || forced.open;
  const openLook = look === "mark" ? "mark" : look === "tile" ? "tile" : look === "playing" || look === "housing" ? undefined : "light";

  return (
    <Target $look={look} label={label} description={description} popup={popup} isOpen={isOpen} testID={testID} style={{ h: height }} onPress={onPress}>
      <Shape role="none" style={tile === undefined ? undefined : { w: tile, h: tile }} $look={look} $ink={isFaint ? "secondary" : "full"} $openLook={isShownOpen ? openLook : undefined} testID={key === undefined ? undefined : `${key}-shape`}>
        {children}
      </Shape>
    </Target>
  );
};
