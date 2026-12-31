import { useSyncExternalStore, type FC } from "react";
import { FileDialogWindow } from "./fileDialogWindow.tsx";
import type { fileRequestServer } from "./fileRequests.ts";
import type { FolderCache } from "./folderCache.ts";

//
// Props.
//

interface FileDialogsProps {
  readonly requests: ReturnType<typeof fileRequestServer>;
  readonly cache: FolderCache;
}

//
// Component.
//

export const FileDialogs: FC<FileDialogsProps> = props => {
  const { requests, cache } = props;
  const open = useSyncExternalStore(requests.subscribe, requests.get);
  return open.map(chooser => <FileDialogWindow key={chooser.windowKey} chooser={chooser} cache={cache} />);
};
