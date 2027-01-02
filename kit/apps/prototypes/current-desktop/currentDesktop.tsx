// The desktop as it is today, on one 1440 by 900 screen: the menu bar, the wallpaper in its rounded area
// under it, the apps' windows, the dock, and the launcher and the Control Center when they are open. Every
// part is the real component over fake data; what a compositor does is stood in for, simply.
import { useEffect, useRef, type FC } from "react";
import { t } from "@rouge-kit/intl";
import { Fakes, native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { ControlColumn } from "../../../../desktop/apps/shell-controls/src/controlColumn.tsx";
import { DockBar } from "../../../../desktop/apps/shell-dock/src/dockBar.tsx";
import { surfaceHeight } from "../../../../desktop/apps/shell-dock/src/dockGeometry.ts";
import { LauncherPanel } from "../../../../desktop/apps/shell-launcher/src/launcherPanel.tsx";
import { PLAIN_BAR } from "../../../../desktop/apps/shell-menubar/src/barShape.ts";
import { TopBar } from "../../../../desktop/apps/shell-menubar/src/topBar.tsx";
import { DesktopApp } from "./desktopApp.tsx";
import { DESKTOP_APPS } from "./desktopApps.ts";
import { DesktopWindow } from "./desktopWindow.tsx";
import { barFakes, columnFakes, dockFakes, launcherFakes } from "./shellFakes.ts";
import { useCurrentDesktop } from "./useCurrentDesktop.ts";

//
// Style.
//

const Screen = tiwi.view`
  relative
  flex
  flex-col
  w-[1440px]
  h-[900px]
  overflow-hidden
  bg-black
`;

const Below = tiwi.view`
  relative
  flex-1
`;

// As the desktop starts, with no picture chosen (desktop/compositor, `--wallpaper gradient`). The Control
// Center crops it at its end, as the compositor moves the desktop's edge: nothing in it changes its place.
const Area = tiwi.view`
  absolute
  top-0
  bottom-0
  start-0
  overflow-hidden
  rounded-[16px]
  corner-continuous
  bg-linear-to-br
  from-[#3d4a5c]
  via-[#5b4a6b]
  to-[#8a6a52]
`;

const DockPlace = tiwi.view`
  absolute
  bottom-0
  start-0
  w-[1440px]
`;

// A press beside the launcher or the Control Center closes it and reaches nothing under it.
const Away = tiwi.view`
  absolute
  inset-0
`;

const LauncherPlace = tiwi.view`
  absolute
  inset-0
  flex
  items-center
  justify-center
`;

const Column = tiwi.view`
  absolute
  top-0
  bottom-0
  end-0
  w-[392px]
`;

//
// Component.
//

export const CurrentDesktop: FC = () => {
  const desktop = useCurrentDesktop();
  const { windows, front, isLauncherOpen, isColumnOpen, appearance, open, close, minimize, move, setLauncherOpen, setColumnOpen } = desktop;
  // The launcher has the keyboard as it opens, whatever window had it: on the desktop it is a surface of its
  // own.
  const launcher = useRef<HostNode>(null);
  useEffect(() => {
    if (isLauncherOpen) {
      void native.focusFirst(launcher);
    }
  }, [isLauncherOpen]);

  // Drawn back to front, each window keeping its own key: its app stays mounted as the order changes.
  return (
    <Screen role="none" appearance={appearance} testID="current-desktop">
      <Fakes fakes={barFakes(desktop)}>
        <TopBar shape={PLAIN_BAR} />
      </Fakes>
      <Below role="none">
        <Area role="none" style={{ w: isColumnOpen ? 1048 : 1440 }}>
          {windows.map(({ id, place, isMinimized }) => (
            <DesktopWindow
              key={id}
              name={DESKTOP_APPS.find(app => app.id === id)!.name}
              place={place}
              isActive={front === id}
              isMinimized={isMinimized}
              testID={`window-${id}`}
              onFocus={() => open(id)}
              onMove={to => move(id, to)}
              onMinimize={() => minimize(id)}
              onClose={() => close(id)}
            >
              <DesktopApp id={id} />
            </DesktopWindow>
          ))}
          <DockPlace role="none" style={{ h: surfaceHeight() }}>
            <Fakes fakes={dockFakes(desktop)}>
              <DockBar size={48} isHiding={false} testID="dock" onHide={() => {}} onTile={() => {}} />
            </Fakes>
          </DockPlace>
          {isColumnOpen ? <Away role="button" aria-label={t`Close Controls and Notifications`} focusable={false} testID="column-away" onPress={() => setColumnOpen(false)} /> : null}
          {isLauncherOpen ? (
            <>
              <Away role="button" aria-label={t`Close the Launcher`} focusable={false} testID="launcher-away" onPress={() => setLauncherOpen(false)} />
              <LauncherPlace ref={launcher} role="none">
                <Fakes fakes={launcherFakes(desktop)}>
                  <LauncherPanel testID="launcher" onClose={() => setLauncherOpen(false)} />
                </Fakes>
              </LauncherPlace>
            </>
          ) : null}
        </Area>
        {isColumnOpen ? (
          <Column role="none" appearance="dark">
            <Fakes fakes={columnFakes(desktop)}>
              <ControlColumn
                isTakingFocus
                testID="control-center"
                onClose={() => setColumnOpen(false)}
                onKey={({ key }) => {
                  if (key === "Escape") {
                    setColumnOpen(false);
                  }
                }}
              />
            </Fakes>
          </Column>
        ) : null}
      </Below>
    </Screen>
  );
};
