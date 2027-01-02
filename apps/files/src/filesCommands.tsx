import type { FC } from "react";
import { Paste, SelectAll, ToggleSidebar, useCommandHandler } from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";
import { Eject, GoApps, GoFiles, GoHome, GoTrash, ViewAsColumns, ViewAsIcons, ViewAsList } from "./commands.ts";
import type { FilesView } from "./windowState.ts";

//
// Props.
//

interface FilesCommandsProps {
  readonly view: FilesView;
  readonly isSidebarVisible: boolean;
  readonly onToggleSidebar: () => void;
  readonly onChangeView: ((view: FilesView) => void) | undefined;
  /** Present in a window that knows the account folder above Files (T2985). */
  readonly onGoHome: (() => void) | undefined;
  readonly onGoFiles: (() => void) | undefined;
  readonly onGoApps: (() => void) | undefined;
  readonly onGoTrash: (() => void) | undefined;
  readonly onEject: (() => void) | undefined;
  /** Into the folder shown. */
  readonly onPaste: (() => void) | undefined;
  /** Everything in the folder shown. */
  readonly onSelectAll: (() => void) | undefined;
}

//
// Component.
//

// The places, views, disk, Paste and Select All of a browser window, for their keys and the menu bar:
// they work from everywhere in the window, but a text field keeps the edit keys for its own text. An
// Open or Save dialog has none of these here.
export const FilesCommands: FC<FilesCommandsProps> = props => {
  const { view, isSidebarVisible, onToggleSidebar, onChangeView, onGoHome, onGoFiles, onGoApps, onGoTrash, onEject, onPaste, onSelectAll } = props;
  useCommandHandler(ToggleSidebar, onToggleSidebar, { title: isSidebarVisible ? t`Hide Sidebar` : t`Show Sidebar` });
  useCommandHandler(ViewAsIcons, () => onChangeView?.("icons"), { isEnabled: !!onChangeView, isChecked: view === "icons" });
  useCommandHandler(ViewAsList, () => onChangeView?.("list"), { isEnabled: !!onChangeView, isChecked: view === "list" });
  useCommandHandler(ViewAsColumns, () => onChangeView?.("columns"), { isEnabled: !!onChangeView, isChecked: view === "columns" });
  useCommandHandler(GoHome, () => onGoHome?.(), { isEnabled: !!onGoHome });
  useCommandHandler(GoFiles, () => onGoFiles?.(), { isEnabled: !!onGoFiles });
  useCommandHandler(GoApps, () => onGoApps?.(), { isEnabled: !!onGoApps });
  useCommandHandler(GoTrash, () => onGoTrash?.(), { isEnabled: !!onGoTrash });
  useCommandHandler(Eject, () => onEject?.(), { isEnabled: !!onEject });
  useCommandHandler(Paste, () => onPaste?.(), { isEnabled: !!onPaste });
  useCommandHandler(SelectAll, () => onSelectAll?.(), { isEnabled: !!onSelectAll });
  return null;
};
