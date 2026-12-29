// The commands of the app that is in front, for the launcher and the list of shortcuts: their
// controller (kit/docs/app-structure.md; T741, kit/docs/proposals/app-commands-on-the-desktop.md).
//
// The app is asked once, as the panel opens, and says all of its menus. What changes in them while the
// panel is there is not followed: it is there at the next opening. If its window is not in front any more, or
// has other menus, there are no commands until then. An app that says nothing, or late, holds up nobody.
//
// The desktop's own are those that the list can run. Their keys are Command's whatever key the person chose
// for the apps' shortcuts: they are the compositor's (desktop/compositor/src/launcher.rs, lock.rs).
import { useCallback, useEffect, useMemo, useState, useSyncExternalStore } from "react";
import { t, useLocale } from "@rouge-kit/intl";
import { controller } from "@rouge-kit/react";
import { chooseInAppMenu, type AppMenu } from "@rouge-kit/shell-app-menus";
import { askForDockKeys, askForLock, askForReader, goToLauncherView, watchCanLock, watchReader } from "@rouge-kit/shell-feed";
import { apps as installedApps, useSystemValue } from "@rouge-kit/system";
import { commandsOf } from "./commandsOf.ts";
import { frontMenus, watchFrontMenus } from "./frontMenus.ts";
import type { LauncherApp } from "./useLauncherApps.ts";

//
// Types.
//

export interface AppCommand {
  /** Its number in the app's answer. */
  readonly id: string;
  readonly name: string;
  /** Where it is in the app's menus, the menu's title first. Empty for one that no menu has. */
  readonly place: readonly string[];
  readonly shortcut: string | undefined;
  /** Undefined for one that has no check. */
  readonly isChecked: boolean | undefined;
  /** It cannot run now. */
  readonly isDisabled: boolean;
  /** The menus that it is an item of, and with them the window it runs in. Undefined for the desktop's own. */
  readonly menu: AppMenu | undefined;
}

/** The app whose window is in front, and what it said. */
export interface FrontCommands {
  readonly app: LauncherApp;
  readonly commands: readonly AppCommand[];
}

export interface AppCommandsController {
  /** Undefined until the app has answered, where it has no commands to say, and as soon as those that it said
   *  can run no more. */
  readonly front: FrontCommands | undefined;
  /** The desktop's own, which work in every app. */
  readonly desktopCommands: readonly AppCommand[];
  /** Runs it in the window that it came from, or nowhere; one of the desktop's own, for a press on this panel. */
  readonly run: (command: AppCommand) => void;
}

//
// Constants.
//

/** The one that shows the apps in the same panel, which stays. */
export const LAUNCHER_COMMAND = "desktop.launcher";
const LOCK_COMMAND = "desktop.lock";
const DOCK_COMMAND = "desktop.dock";
const READER_COMMAND = "desktop.screenReader";

//
// Functions.
//

const desktopCommand = (id: string, name: string, shortcut: string, isChecked?: boolean): AppCommand => ({
  id, name, place: [], shortcut, isChecked, isDisabled: false, menu: undefined,
});

//
// Controller.
//

export const useAppCommands = controller(function useAppCommands(): AppCommandsController {
  const installed = useSystemValue(installedApps.names);
  const { language } = useLocale();
  // (In the first picture already, where they are read.)
  const read = useSyncExternalStore(watchFrontMenus, frontMenus);
  const [canLock, setCanLock] = useState(false);
  useEffect(() => {
    const { now, stop } = watchCanLock(setCanLock);
    setCanLock(now === true);
    return stop;
  }, []);
  const [isReaderOn, setReaderOn] = useState<boolean>();
  useEffect(() => {
    const { now, stop } = watchReader(setReaderOn);
    setReaderOn(now);
    return stop;
  }, []);

  const front = useMemo(() => {
    if (!read?.appId) {
      return undefined;
    }
    const { appId: id, menu, rows } = read;
    const { names, icons } = installed.kind === "value" ? installed.value : { names: undefined, icons: undefined };
    return { app: { id, name: names?.get(id) || id, icon: icons?.get(id) }, commands: commandsOf(menu, rows) };
  }, [installed, read]);

  const desktopCommands = useMemo(() => [
    desktopCommand(LAUNCHER_COMMAND, t.string`Launcher`, "Meta+Space"),
    desktopCommand("desktop.shortcuts", t.string`Shortcuts`, "Meta+?"),
    desktopCommand(DOCK_COMMAND, t.string`Go to the Dock`, "Ctrl+F3"),
    ...(canLock ? [desktopCommand(LOCK_COMMAND, t.string`Lock Screen`, "Ctrl+Meta+Q")] : []),
    ...(isReaderOn === undefined ? [] : [desktopCommand(READER_COMMAND, t.string`Screen Reader`, "Meta+F5", isReaderOn)]),
  ], [canLock, isReaderOn, language]);

  const run = useCallback((command: AppCommand) => {
    if (command.menu) {
      void chooseInAppMenu(command.menu, Number(command.id));
    } else if (command.id === LAUNCHER_COMMAND) {
      goToLauncherView("apps");
    } else if (command.id === DOCK_COMMAND) {
      askForDockKeys();
    } else if (command.id === LOCK_COMMAND) {
      askForLock();
    } else if (command.id === READER_COMMAND) {
      askForReader(!command.isChecked);
    }
  }, []);

  return { front, desktopCommands, run };
});
