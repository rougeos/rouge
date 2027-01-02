import type { FC } from "react";
import { useCommandHandler } from "@rouge-kit/commands";
import { Eject, GoFiles, ViewAsColumns, ViewAsIcons, ViewAsList } from "./commands.ts";
import type { FilesView } from "./windowState.ts";

//
// Props.
//

interface FilesCommandsProps {
  readonly view: FilesView;
  readonly onChangeView: ((view: FilesView) => void) | undefined;
  readonly onGoFiles: (() => void) | undefined;
  readonly onEject: (() => void) | undefined;
}

//
// Component.
//

// The places, views and disk of a browser window, for their keys and the menu bar: they work from
// everywhere in the window. An Open or Save dialog has none of these.
export const FilesCommands: FC<FilesCommandsProps> = props => {
  const { view, onChangeView, onGoFiles, onEject } = props;
  useCommandHandler(ViewAsIcons, () => onChangeView?.("icons"), { isEnabled: !!onChangeView, isChecked: view === "icons" });
  useCommandHandler(ViewAsList, () => onChangeView?.("list"), { isEnabled: !!onChangeView, isChecked: view === "list" });
  useCommandHandler(ViewAsColumns, () => onChangeView?.("columns"), { isEnabled: !!onChangeView, isChecked: view === "columns" });
  useCommandHandler(GoFiles, () => onGoFiles?.(), { isEnabled: !!onGoFiles });
  useCommandHandler(Eject, () => onEject?.(), { isEnabled: !!onEject });
  return null;
};
