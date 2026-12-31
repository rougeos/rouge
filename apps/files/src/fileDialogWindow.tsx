import { useState, useSyncExternalStore, type FC } from "react";
import { select, t } from "@rouge-kit/intl";
import { Window } from "@rouge-kit/react";
import { FileDialog, simpleSaveSize } from "./fileDialog.tsx";
import type { FileChooser } from "./fileRequests.ts";
import type { FolderCache } from "./folderCache.ts";
import { FileDialogContext } from "./useFileDialog.ts";

//
// Constants.
//

const FULL = { width: 980, height: 600 };
const FULL_MINIMUM = { width: 680, height: 360 };

//
// Props.
//

interface FileDialogWindowProps {
  readonly chooser: FileChooser;
  readonly cache: FolderCache;
}

//
// Component.
//

export const FileDialogWindow: FC<FileDialogWindowProps> = props => {
  const { chooser, cache } = props;
  const { app, dialog, kind, parent, isModal, presented, windowKey } = chooser;
  const state = useSyncExternalStore(dialog.subscribe, dialog.get);
  const [simpleSize, setSimpleSize] = useState(() => kind === "save" ? simpleSaveSize(!!state?.filters.length) : undefined);
  const [browseSize, setBrowseSize] = useState(FULL);
  if (!state) {
    return undefined;
  }
  const folderMode = chooser.allowsSeveral ? "multiple" : "single";
  const fallback = kind === "save" ? t`Save`
    : state.picksFolders ? t`${select(folderMode, { multiple: "Choose Folders", other: "Choose Folder" })}`
    : t`Open`;
  const title = !app.name ? chooser.title || fallback
    : kind === "save" ? t`Save from ${app.name}`
    : state.picksFolders ? t`${select(folderMode, { multiple: "Choose Folders", other: "Choose Folder" })} for ${app.name}`
    : t`Open in ${app.name}`;

  return (
    <Window
      id={`dialog:${windowKey}`}
      title={title}
      isRestorable={false}
      parent={parent}
      isModal={isModal}
      isLoading={!state.snapshot}
      size={simpleSize ?? browseSize}
      minSize={simpleSize ?? FULL_MINIMUM}
      onResizeEnd={kind === "save" && !simpleSize ? setBrowseSize : undefined}
      onShown={presented}
      onClose={dialog.cancel}
    >
      <FileDialogContext.Provider value={{ chooser, state, cache }}>
        <FileDialog title={title} isAppWindow testID="file-dialog" onSimpleSizeChange={setSimpleSize} />
      </FileDialogContext.Provider>
    </Window>
  );
};
