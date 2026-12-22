// The menu bar's band (T430), as the Desktop prototype's black bar draws it (T133;
// apps/prototypes/desktop/desktop.tsx, `TopBar` with the `black` look): 28 pt of black, the
// system menu's mark and the focused app's name at the start, the battery and the clock at the
// end, in the dark appearance's primary ink (white at 90%). Its first and last ink stand 16 pt
// from the screen's edges: the band's 8 pt of padding and each end item's own 8.
//
// Early: only what is true. Not yet, and absent rather than drawn: the app's menus (after its
// name, once the command system publishes them, T094), what the system menu holds, and the status
// items that need the base system (network, sound, Bluetooth, notifications, the Control Center;
// T197), before the battery at the end. The two rows are laid out to take them.
import type { FC, ReactNode } from "react";
import { Row } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { BatteryStatus } from "./batteryStatus.tsx";
import { Clock } from "./clock.tsx";
import { FocusedAppName } from "./focusedAppName.tsx";
import { DEFAULT_MARK, SystemMenu, type SystemMark } from "./systemMenu.tsx";

//
// Constants.
//

/** The bar's height in points: the prototype's, and the thickness the surface declares (main.tsx),
 *  so the space it reserves at the top of the screen. The Band's `h-7` below is the same 28 pt,
 *  so that the canvas, which has no surface, draws the bar at its height. */
export const BAR_HEIGHT = 28;

//
// Props.
//

interface TopBarProps {
  /** The system menu's mark. Default: the one in use until the owner picks one. */
  readonly mark?: SystemMark;
  /** The base system's status items, before the battery. None on the screen yet: the canvas puts
   *  a few of the icon set's there to judge the scale of the status icons. */
  readonly status?: ReactNode;
}

//
// Style.
//

const Band = tiwi(Row)`
  items-center
  h-7
  px-2
  gap-0.5
  bg-black
`;

// The app's name, and its menus after it when they come. It gives way first when the bar is
// short of room: the name is cut, the end is not.
const Start = tiwi(Row)`
  items-center
  shrink
`;

const Spacer = tiwi.view`
  grow
`;

// The status: the items of the base system before the battery when they come, the clock last.
const End = tiwi(Row)`
  items-center
  shrink-0
  gap-3
  px-2
  text-white/90
`;

//
// Component.
//

export const TopBar: FC<TopBarProps> = props => {
  const { mark = DEFAULT_MARK, status } = props;

  return (
    <Band role="group" aria-label={t`Menu bar`} testID="menu-bar">
      <Start role="none">
        <SystemMenu mark={mark} />
        <FocusedAppName />
      </Start>
      <Spacer role="none" />
      <End role="group" aria-label={t`Status`}>
        {status}
        <BatteryStatus />
        <Clock />
      </End>
    </Band>
  );
};
