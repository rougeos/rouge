// The dock's folders and what a press in one does: its controller of the folders (T774).
//
// Each is followed for as long as it is in the dock, so that it opens whole. A folder that is not on
// the disk is not in the dock, and comes back with it.
import { useEffect, useState } from "react";
import { openRegularFile } from "@rouge-kit/fs";
import { readPicture } from "@rouge-kit/pictures";
import { controller, log, type DecodedImage } from "@rouge-kit/react";
import { folders as systemFolders, useSystemValue, type FolderPath } from "@rouge-kit/system";
import { pictureFormat } from "./fileKind.ts";
import { folderContents, type FolderContents, type ItemPicture } from "./folderContents.ts";
import { folderPlace, openItem, openPlace, type FolderPlace } from "./openFolderItem.ts";
import type { FolderView, KeptFolder } from "./tables.ts";
import { useDockSettings } from "./useDockSettings.ts";

//
// Types.
//

export interface DockFolder extends KeptFolder {
  readonly place: FolderPlace;
  readonly contents: FolderContents<DecodedImage>;
}

export interface DockFoldersController {
  /** In their order. Undefined until it is known where they are. */
  readonly folders: readonly DockFolder[] | undefined;
  readonly onOpenItem: (folder: DockFolder, name: string | Uint8Array) => void;
  readonly onOpenFolder: (folder: DockFolder) => void;
  readonly onView: (folder: DockFolder, view: FolderView) => void;
  readonly onRemove: (folder: DockFolder) => void;
}

interface Followed extends Pick<DockFolder, "place" | "contents"> {
  /** Its path, as text that can be compared. */
  readonly key: string;
}

//
// Constants.
//

/** The dock comes whole, and does not wait longer than this for a disk that does not answer. */
const PATIENCE_MS = 1000;

//
// Controller.
//

export const useDockFolders = controller(function useDockFolders(): DockFoldersController {
  const { isRead, folders: kept, onFolderView, onFolderRemove } = useDockSettings();
  const standard = useSystemValue(systemFolders.standard);
  const [hasWaited, setHasWaited] = useState(false);
  const [followed, setFollowed] = useState<Followed | undefined>(undefined);

  useEffect(() => {
    const timer = setTimeout(() => setHasWaited(true), PATIENCE_MS);
    return () => clearTimeout(timer);
  }, []);

  // The same path is given anew with each change of another folder: it is followed on by its bytes.
  const downloads = isRead && standard.kind === "value" && kept.length > 0 ? standard.value.downloads : undefined;
  const key = downloads && Buffer.from(downloads).toString("latin1");
  useEffect(() => {
    if (key === undefined || downloads === undefined) {
      return;
    }
    const place = folderPlace(downloads);
    const contents = folderContents<DecodedImage>(place.path, (wanted, signal) => pictureOf(place, wanted, signal));
    setFollowed({ key, place, contents });
    return () => {
      setFollowed(undefined);
      contents.end();
    };
  }, [key]);

  const isKnown = isRead && standard.kind !== "unknown" && followed?.key === key;
  const report = (error: Error) => log(`[dock] a file could not be opened: ${error.name}`);

  return {
    folders: isKnown || hasWaited ? kept.flatMap(folder => (followed ? [{ ...folder, place: followed.place, contents: followed.contents }] : [])) : undefined,
    onOpenItem: ({ place }, name) => void openItem(place, name).catch(report),
    onOpenFolder: ({ place }) => void openPlace(place).catch(report),
    onView: ({ word }, view) => onFolderView(word, view),
    onRemove: ({ word }) => onFolderRemove(word),
  };
});

/** Decoded by the system's helper, in a sandbox made for that one file, and never in the desktop. */
async function pictureOf(place: FolderPlace, { item, side }: ItemPicture, signal: AbortSignal): Promise<DecodedImage | undefined> {
  const { constants } = process.getBuiltinModule("node:fs");
  const { open } = process.getBuiltinModule("node:fs/promises");
  const format = pictureFormat(Buffer.from(item.name).toString());
  const directory = await open(place.path, constants.O_RDONLY | constants.O_DIRECTORY);
  const opened = await openRegularFile(directory, item.name).finally(() => directory.close());
  if (opened.kind !== "opened") {
    return undefined;
  }
  try {
    if (!format || signal.aborted) {
      return undefined;
    }
    const read = await readPicture({ file: opened.file, size: { width: side, height: side }, fit: "contain", formats: [format], isBackground: true, signal });
    return read.kind === "picture" ? read.image : undefined;
  } finally {
    await opened.file.close();
  }
}
