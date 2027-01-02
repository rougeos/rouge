import type { FC } from "react";
import { Paste, ToggleSidebar, useCommandHandler } from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";
import { Eject, GoFiles, ViewAsColumns, ViewAsIcons, ViewAsList } from "./commands.ts";
import type { FilesView } from "./windowState.ts";

//
// Props.
//

interface FilesCommandsProps {
  readonly view: FilesView;
  readonly isSidebarVisible: boolean;
  readonly onToggleSidebar: () => void;
  readonly onChangeView: ((view: FilesView) => void) | undefined;
  readonly onGoFiles: (() => void) | undefined;
  readonly onEject: (() => void) | undefined;
  /** Into the folder shown. */
  readonly onPaste: (() => void) | undefined;
}

//
// Component.
//

// The places, views, disk and Paste of a browser window, for their keys and the menu bar: they work
// from everywhere in the window, but a text field keeps Paste for its own text. An Open or Save dialog
// has none of these.
export const FilesCommands: FC<FilesCommandsProps> = props => {
  const { view, isSidebarVisible, onToggleSidebar, onChangeView, onGoFiles, onEject, onPaste } = props;
  useCommandHandler(ToggleSidebar, onToggleSidebar, { title: isSidebarVisible ? t`Hide Sidebar` : t`Show Sidebar` });
  useCommandHandler(ViewAsIcons, () => onChangeView?.("icons"), { isEnabled: !!onChangeView, isChecked: view === "icons" });
  useCommandHandler(ViewAsList, () => onChangeView?.("list"), { isEnabled: !!onChangeView, isChecked: view === "list" });
  useCommandHandler(ViewAsColumns, () => onChangeView?.("columns"), { isEnabled: !!onChangeView, isChecked: view === "columns" });
  useCommandHandler(GoFiles, () => onGoFiles?.(), { isEnabled: !!onGoFiles });
  useCommandHandler(Eject, () => onEject?.(), { isEnabled: !!onEject });
  useCommandHandler(Paste, () => onPaste?.(), { isEnabled: !!onPaste });
  return null;
};
