// The commands of the app that is in front, for the launcher and the list of shortcuts: their
// controller (kit/docs/app-structure.md; T741, kit/docs/proposals/app-commands-on-the-desktop.md).
//
// The app is asked once, as the panel opens, and says all of its menus. What changes in them while the
// panel is there is not followed: it is there at the next opening. If its window is not in front any more, or
// has other menus, there are no commands until then. An app that says nothing, or late, holds up nobody.
import { useCallback, useEffect, useMemo, useState } from "react";
import { controller } from "@rouge-kit/react";
import { chooseInAppMenu, readFrontMenus, watchAppMenus, type AppMenu, type ReadAppMenu } from "@rouge-kit/shell-app-menus";
import { watchLauncher } from "@rouge-kit/shell-feed";
import { apps as installedApps, useSystemValue } from "@rouge-kit/system";
import { commandsOf } from "./commandsOf.ts";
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
  /** Runs it in the window that it came from, or nowhere. */
  readonly run: (command: AppCommand) => void;
}

//
// Constants.
//

const NO_COMMANDS: readonly AppCommand[] = [];

//
// Controller.
//

export const useAppCommands = controller(function useAppCommands(): AppCommandsController {
  const installed = useSystemValue(installedApps.names);
  const [read, setRead] = useState<ReadAppMenu | undefined>(undefined);

  useEffect(() => {
    let stopReading = () => {};
    const see = (isOpen: boolean) => {
      stopReading();
      stopReading = isOpen ? readFrontMenus(setRead) : () => {};
      setRead(undefined);
    };
    watchAppMenus();
    const { now, stop } = watchLauncher(event => see(event === "opened"));
    see(now === "opened");
    return () => {
      stop();
      stopReading();
    };
  }, []);

  const front = useMemo(() => {
    if (!read?.appId) {
      return undefined;
    }
    const { appId: id, menu, rows } = read;
    const { names, icons } = installed.kind === "value" ? installed.value : { names: undefined, icons: undefined };
    return { app: { id, name: names?.get(id) || id, icon: icons?.get(id) }, commands: commandsOf(menu, rows) };
  }, [installed, read]);

  const run = useCallback((command: AppCommand) => {
    if (command.menu) {
      void chooseInAppMenu(command.menu, Number(command.id));
    }
  }, []);

  return { front, desktopCommands: NO_COMMANDS, run };
});
