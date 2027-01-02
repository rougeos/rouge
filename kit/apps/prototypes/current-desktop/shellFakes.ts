// The controllers of the desktop's shell over the current desktop: the menu bar, the dock, the launcher
// and the Control Center are the real components, and act on the windows through these. Each list is for
// its own <Fakes>, beside the apps' and never around them. Every value is made up.
import { useState } from "react";
import { approvedIconFakes } from "@rouge-kit/components/canvas-icons";
import { runNow } from "@rouge-kit/canvas";
import { fake, type Fake } from "@rouge-kit/react";
import { useBattery } from "@rouge-kit/shell-db/battery";
import { bluetoothFixture, fixtureHeadphones } from "@rouge-kit/shell-controls/bluetoothFixture";
import { useBluetooth } from "@rouge-kit/shell-controls/useBluetooth";
import { soundFixture } from "@rouge-kit/shell-controls/soundFixture";
import { useSound } from "@rouge-kit/shell-controls/useSound";
import { useWifi } from "@rouge-kit/shell-controls/useWifi";
import { useDoNotDisturb, useHasNewNotices } from "@rouge-kit/shell-notices";
import { readAppMenuRows } from "@rouge-kit/system";
import { fakesOf as columnServices, LAPTOP } from "../../../../desktop/apps/shell-controls/src/controlCenter.canvas.tsx";
import { useDarkMode } from "../../../../desktop/apps/shell-controls/src/useDarkMode.ts";
import { useDesktopEdge } from "../../../../desktop/apps/shell-controls/src/useDesktopEdge.ts";
import type { DockApp } from "../../../../desktop/apps/shell-dock/src/dockRow.ts";
import { useDockApps } from "../../../../desktop/apps/shell-dock/src/useDockApps.ts";
import { useDockFolders } from "../../../../desktop/apps/shell-dock/src/useDockFolders.ts";
import { useDockTrash } from "../../../../desktop/apps/shell-dock/src/useDockTrash.ts";
import { useAppCommands } from "../../../../desktop/apps/shell-launcher/src/useAppCommands.ts";
import { useIconsAhead } from "../../../../desktop/apps/shell-launcher/src/useIconsAhead.ts";
import { useLauncherApps } from "../../../../desktop/apps/shell-launcher/src/useLauncherApps.ts";
import { useAppMenus } from "../../../../desktop/apps/shell-menubar/src/useAppMenus.ts";
import { useAppName } from "../../../../desktop/apps/shell-menubar/src/useAppName.ts";
import { useAppNameMenu } from "../../../../desktop/apps/shell-menubar/src/useAppNameMenu.ts";
import { useClock } from "../../../../desktop/apps/shell-menubar/src/useClock.ts";
import { useDesktops } from "../../../../desktop/apps/shell-menubar/src/useDesktops.ts";
import { useFocusedApp } from "../../../../desktop/apps/shell-menubar/src/useFocusedApp.ts";
import { useSessionEnd } from "../../../../desktop/apps/shell-menubar/src/useSessionEnd.ts";
import { useSystemMenu } from "../../../../desktop/apps/shell-menubar/src/useSystemMenu.ts";
import { APP_ICON_PIXELS } from "./appIconPixels.ts";
import { DESKTOP_APPS, type DesktopAppId } from "./desktopApps.ts";
import type { CurrentDesktopController } from "./useCurrentDesktop.ts";

//
// Constants.
//

/** The bar's clock is the computer's own. Only where pictures are taken to be compared does it stand still,
 *  at the menu bar entries' time. */
const CLOCK = process.env.KIT_CANVAS_MODE === "snapshot"
  ? [fake(useClock, () => ({ now: runNow(Date.UTC(2026, 0, 15, 16, 40)).getTime(), offset: 0 }))]
  : [];

const NOTHING = () => {};
const ICONS = approvedIconFakes(APP_ICON_PIXELS);

const appOf = (id: string) => DESKTOP_APPS.find(app => app.id === id);

/** What each menu holds: the first number of a menu's rows is its title's, times ten. */
const rowsOf = (title: string) => readAppMenuRows(title === "File"
  ? [
    { id: 11, title: "New Window", shortcut: ["Super", "N"], isDisabled: true },
    { id: 12, isSeparator: true },
    { id: 13, title: "Minimize", shortcut: ["Super", "M"] },
    { id: 14, title: "Close Window", shortcut: ["Super", "W"] },
  ]
  : [
    { id: 21, title: "Cut", shortcut: ["Super", "X"], isDisabled: true },
    { id: 22, title: "Copy", shortcut: ["Super", "C"], isDisabled: true },
    { id: 23, title: "Paste", shortcut: ["Super", "V"], isDisabled: true },
  ]);

//
// Fakes.
//

export const barFakes = (desktop: CurrentDesktopController): readonly Fake[] => {
  const { front, windows, isColumnOpen, setColumnOpen, close, minimize, hideOthers, showAll } = desktop;
  const app = front === undefined ? undefined : appOf(front);

  return [
    ...ICONS,
    fake(useFocusedApp, () => ({ app: app && { appId: app.id, title: app.name } })),
    fake(useAppName, appId => ({ name: appId && (appOf(appId)?.name ?? appId) })),
    fake(useAppMenus, function useShownMenus() {
      const [open, setOpen] = useState<number>();
      const titles = app?.menus ?? [];
      return {
        id: app?.id ?? "none",
        titles: readAppMenuRows(titles.map((title, i) => ({ id: i + 1, title, isMenu: true }))),
        open: open === undefined ? undefined : { title: open, state: "ready" as const, rows: rowsOf(titles[open - 1] ?? "") },
        onOpenChange: setOpen,
        choose: row => {
          if (row === 13 && front) {
            minimize(front);
          } else if (row === 14 && front) {
            close(front);
          }
        },
      };
    }),
    fake(useAppNameMenu, () => ({
      window: windows.find(window => window.id === front)?.window,
      isFullScreen: false,
      canQuit: true,
      onHide: () => front && minimize(front),
      onHideOthers: hideOthers,
      onShowAll: showAll,
      onQuit: () => front && close(front),
      onLeaveFullScreen: NOTHING,
    })),
    fake(useSystemMenu, () => ({
      personName: "Alex Morgan", offered: ["about", "settings", "sleep", "restart", "shutDown", "lock", "signOut"],
      asked: [], choose: NOTHING, isReady: true, follow: NOTHING,
    })),
    fake(useSessionEnd, () => ({
      question: undefined, waiting: undefined, begun: undefined, reopening: undefined, confirm: NOTHING, cancel: NOTHING, stopWaiting: NOTHING, endAnyway: NOTHING,
    })),
    fake(useDesktopEdge, () => ({
      isAvailable: true, isWanted: isColumnOpen, isIn: isColumnOpen, row: undefined,
      toggle: () => setColumnOpen(!isColumnOpen), close: () => setColumnOpen(false),
      hear: NOTHING, openFrom: NOTHING, goIn: NOTHING, leave: NOTHING, keyboardLeft: NOTHING,
    })),
    fake(useDesktops, () => ({ row: { all: [1], inSight: 1 }, go: NOTHING })),
    ...CLOCK,
    fake(useBattery, () => ({ battery: LAPTOP.battery })),
    fake(useWifi, () => ({
      shown: { kind: "joined" as const, name: "Home", bars: 3, internet: "usual" as const }, isOn: true, rows: [], isBusy: false,
      failure: undefined, question: undefined, setOn: NOTHING, join: NOTHING,
    })),
    fake(useBluetooth, () => bluetoothFixture([fixtureHeadphones])),
    fake(useSound, () => soundFixture()),
    fake(useDoNotDisturb, () => ({ isOn: false, set: NOTHING })),
    fake(useHasNewNotices, () => false),
  ];
};

export const dockFakes = (desktop: CurrentDesktopController): readonly Fake[] => {
  const { front, windows, open, close, minimize, setLauncherOpen, isLauncherOpen } = desktop;
  const apps = desktop.apps.map((app): DockApp => ({
    id: app.id, name: app.name, icon: app.icon, condition: windows.some(window => window.id === app.id) ? "running" : "closed",
    isKept: true, isSystem: true, isInFront: front === app.id, state: undefined, windows: [],
  }));
  const minimized = windows.filter(window => window.isMinimized).map(({ id, window }) => ({
    window, name: appOf(id)!.name, icon: appOf(id)!.icon, picture: undefined, isComing: false,
  }));

  return [
    ...ICONS,
    fake(useDockApps, () => ({
      apps, minimized, movingApp: undefined,
      onLauncher: () => setLauncherOpen(!isLauncherOpen),
      onPress: app => open(app.id as DesktopAppId),
      onAsk: NOTHING,
      onBring: number => {
        const window = windows.find(each => each.window === number);
        if (window) {
          open(window.id);
        }
      },
      onMove: NOTHING, onKeep: NOTHING, onDismiss: NOTHING,
      onQuit: app => close(app.id as DesktopAppId),
      onForceQuit: app => close(app.id as DesktopAppId),
    })),
    fake(useDockFolders, () => ({ folders: [], onOpenItem: NOTHING, onOpenFolder: NOTHING, onView: NOTHING, onRemove: NOTHING })),
    fake(useDockTrash, () => ({ trash: undefined, onOpenTrash: NOTHING, onEmptyTrash: NOTHING })),
  ];
};

export const launcherFakes = (desktop: CurrentDesktopController): readonly Fake[] => [
  ...ICONS,
  fake(useLauncherApps, () => ({
    apps: desktop.apps.toSorted((a, b) => a.name.localeCompare(b.name)).map(({ id, name, icon }) => ({ id, name, icon })),
    failed: undefined,
    start: app => desktop.open(app.id as DesktopAppId),
  })),
  fake(useAppCommands, () => ({ front: undefined, desktopCommands: [], run: NOTHING })),
  fake(useIconsAhead, NOTHING),
];

export const columnFakes = (desktop: CurrentDesktopController): readonly Fake[] => [
  ...columnServices(LAPTOP),
  fake(useDarkMode, () => ({ isDark: desktop.appearance === "dark", setDark: isDark => desktop.setAppearance(isDark ? "dark" : "light") })),
];
