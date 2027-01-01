// The menu bar's band (T430), as the Desktop prototype's black bar draws it (T133;
// apps/prototypes/desktop/desktop.tsx, `TopBar` with the `black` look): 28 pt of black, the
// system menu's mark, the focused app's name and its menus at the start, how the person types (for one who has
// several ways), Bluetooth, Wi-Fi, sound, the battery and the clock at the end, in the dark appearance's primary
// ink (white at 90%). Its first and last ink stand 16 pt from the screen's edges: 8 pt of each end item's press
// target beside its shape and the shape's own 8. The band has no padding: the two end items reach the screen's edges.
// Between two pressed shapes there is bar, 4 pt in the status and 2 pt between the titles (T2745), and
// each item takes its share of it and the bar's whole height as its press target (barItem.tsx, T2768):
// targets stand against each other in a row, and the status reaches back by its half. Before the status, a
// dot for each desktop while there are several (T629). An app that does not answer has its icon at the
// start of those, and in front its name and menus are gray (T662).
//
// Only what is true is drawn: an app whose menus are not known has its name alone. The clock opens the Control
// Center (desktop/apps/shell-controls), where the compositor can make room.
//
// With one of its menus open, Left and Right go along them, the clock's Control Center among them, and
// round at the ends (T1790). What opens nothing is passed by. The key into the bar, Control-Escape, opens the
// system menu; over an app in full screen it opens the menu under the app's name, and before
// that menu's title is the button that leaves full screen (T1639).
import { useContext, useEffect, useRef, useState, type FC, type ReactNode } from "react";
import { Icon, MenuGroup, MenuRow, Row } from "@rouge-kit/components";
import { minimize2 } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { addKeyListener, SurfaceContext } from "@rouge-kit/react";
import { useDesktopEdge } from "@rouge-kit/shell-controls/edge";
import { useDoNotDisturb, useHasNewNotices } from "@rouge-kit/shell-notices";
import { tiwi } from "@rouge-kit/style";
import { AppMenus } from "./appMenus.tsx";
import { AppStatusItems } from "./appStatusItems.tsx";
import { BarItem } from "./barItem.tsx";
import { BarHeightContext, PLAIN_BAR, type BarShape } from "./barShape.ts";
import { BatteryStatus } from "./batteryStatus.tsx";
import { BluetoothStatus } from "./bluetoothStatus.tsx";
import { Clock } from "./clock.tsx";
import { DesktopDots } from "./desktopDots.tsx";
import { GameStatus } from "./gameStatus.tsx";
import { RecordingStatus } from "./recordingStatus.tsx";
import { SessionWaitingItem } from "./sessionWaitingItem.tsx";
import { SoundStatus } from "./soundStatus.tsx";
import { StuckAppsItem } from "./stuckAppsItem.tsx";
import { SystemMenu } from "./systemMenu.tsx";
import { TypingStatus } from "./typingStatus.tsx";
import { useAppName } from "./useAppName.ts";
import { useAppNameMenu } from "./useAppNameMenu.ts";
import { useFocusedApp } from "./useFocusedApp.ts";
import { useStuckApps } from "./useStuckApps.ts";
import { WifiStatus } from "./wifiStatus.tsx";

//
// Constants.
//

/** The bar's height in points on a plain display: the prototype's, and the part of the surface's
 *  thickness it reserves at the top of the screen (menuBar.tsx). It takes the pointer, the part of the
 *  surface under it does not (T555). */
export const BAR_HEIGHT = PLAIN_BAR.height;

//
// Props.
//

interface TopBarProps {
  readonly shape: BarShape;
  /** The base system's status items, before the battery. None on the screen yet: the canvas puts
   *  a few of the icon set's there to judge the scale of the status icons. */
  readonly status?: ReactNode;
  /** Previews only: the system menu drawn open. */
  readonly isSystemMenuOpen?: boolean;
  /** Previews only: the menu of the app with this title drawn open. */
  readonly openAppMenu?: string;
  /** Previews only, the key into the bar (T1790): each new number above 0 opens or closes the system menu. */
  readonly systemMenuRequest?: number;
}

//
// Style.
//

const Band = tiwi(Row)`
  items-center
  bg-black
`;

// The app's name, and its menus after it. It gives way first when the bar is short of room: the last menus are cut,
// and the end is not.
const Start = tiwi(Row)`
  items-center
  shrink
  overflow-hidden
`;

const Spacer = tiwi.view`
  grow
`;

// The status: the items of the base system before the battery when they come, the clock last.
const End = tiwi(Row)`
  items-center
  shrink-0
  -ms-0.5
  text-white/90
`;

//
// Component.
//

export const TopBar: FC<TopBarProps> = props => {
  const { shape, status, isSystemMenuOpen, openAppMenu, systemMenuRequest } = props;
  const { isAvailable, isWanted, toggle, openFrom, leave } = useDesktopEdge();
  const { isOn: isDoNotDisturb } = useDoNotDisturb();
  const hasNewNotices = useHasNewNotices();
  // The key into the bar, Control-Escape: the compositor gives the bar the keyboard and then the
  // key (desktop/compositor/src/menu_key.rs). Only on a surface of its own, not in a preview.
  const surface = useContext(SurfaceContext);
  const [systemKeys, setSystemKeys] = useState(0);
  const [appKeys, setAppKeys] = useState(0);
  // Over a full screen app that has a menu under its name, the key opens that one (T1639).
  const { isFullScreen, onLeaveFullScreen } = useAppNameMenu();
  const { app } = useFocusedApp();
  const { name } = useAppName(app?.appId);
  const isToApp = useRef(false);
  // (An app that does not answer has its menus off: the key then opens the system menu.)
  const { apps: stuck } = useStuckApps();
  isToApp.current = isFullScreen && name !== undefined && !stuck.some((one) => one.isInFront);
  useEffect(() => surface ? addKeyListener((key) => {
    if (key.ctrl && !key.repeat && key.key === "Escape") {
      (isToApp.current ? setAppKeys : setSystemKeys)((n) => n + 1);
    }
  }, surface) : undefined, [surface]);

  return (
    <Band role="group" aria-label={t`Menu bar`} testID="menu-bar" takesPointer style={{ h: shape.height }}>
      <BarHeightContext.Provider value={shape.height}>
        <MenuRow>
          <Start role="none">
            {/* One group: with a menu of one of these open, the pointer on another opens that one (T3007). */}
            <MenuGroup>
              <SystemMenu isInitiallyOpen={isSystemMenuOpen} openRequest={systemMenuRequest ?? systemKeys} />
              {isFullScreen ? (
                <BarItem look="title" label={t`Leave Full Screen`} testID="menu-bar-leave" onPress={onLeaveFullScreen}>
                  <Icon icon={minimize2} size={16} stroke={1.75} />
                </BarItem>
              ) : undefined}
              <AppMenus initiallyOpen={openAppMenu} openRequest={appKeys} />
            </MenuGroup>
          </Start>
          <Spacer role="none" />
          {/* First of what stands at the end: as it comes and goes, nothing else moves. */}
          <StuckAppsItem testID="menu-bar-stuck" />
          <SessionWaitingItem />
          <DesktopDots />
          <End role="group" aria-label={t`Status`}>
            <RecordingStatus />
            {status}
            <AppStatusItems />
            <GameStatus />
            <TypingStatus />
            <BluetoothStatus />
            <WifiStatus />
            <SoundStatus />
            <BatteryStatus />
            <Clock
              isDoNotDisturb={isDoNotDisturb}
              hasNewNotices={hasNewNotices}
              isOpen={isWanted}
              onPress={isAvailable ? toggle : undefined}
              onArrive={openFrom}
              onLeave={leave}
            />
          </End>
        </MenuRow>
      </BarHeightContext.Provider>
    </Band>
  );
};
