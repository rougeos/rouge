// The commands of the app that is in front, for the launcher and the list of shortcuts: their
// controller (kit/docs/app-structure.md; T741, kit/docs/proposals/app-commands-on-the-desktop.md).
//
// Nobody is asked yet: the way from an app to here is not built, so there are none. The canvas gives
// made-up ones.
import { controller } from "@rouge-kit/react";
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
}

export interface AppCommandsController {
  /** The app whose window had the keyboard when the panel opened. */
  readonly app: LauncherApp | undefined;
  readonly commands: readonly AppCommand[];
  /** The desktop's own, which work in every app. */
  readonly desktopCommands: readonly AppCommand[];
  readonly run: (command: AppCommand) => void;
}

//
// Constants.
//

const NOTHING: AppCommandsController = { app: undefined, commands: [], desktopCommands: [], run: () => {} };

//
// Controller.
//

export const useAppCommands = controller(function useAppCommands(): AppCommandsController {
  return NOTHING;
});
