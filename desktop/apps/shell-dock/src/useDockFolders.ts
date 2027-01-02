// The dock's folders and what a press in one does: its controller of the folders (T774, T780).
//
// Each is followed for as long as it is in the dock, so that it opens whole. A folder that is not on
// the disk is not in the dock, and comes back with it. Two that are one folder are there once.
import { useEffect, useMemo, useRef, useState } from "react";
import { openRegularFile } from "@rouge-kit/fs";
import { readPicture } from "@rouge-kit/pictures";
import { controller, log, type DecodedImage } from "@rouge-kit/react";
import { leaveDock } from "@rouge-kit/shell-feed";
import { folders as systemFolders, useSystemValue, type FolderPath } from "@rouge-kit/system";
import { pictureFormat } from "./fileKind.ts";
import { followFolder } from "./folderItems.ts";
import { folderContents, type FolderContents, type ItemPicture } from "./folderContents.ts";
import { folderPlace, filesFolder, openItem, openPlace, type FolderPlace } from "./openFolderItem.ts";
import { placeOf, type FolderView, type KeptFolder } from "./tables.ts";
import { setTrashReport } from "./trashReports.ts";
import { useDockSettings } from "./useDockSettings.ts";
import { useFoldersService } from "./useFoldersService.ts";

//
// Types.
//

export type DockFolder = KeptFolder & {
  readonly place: FolderPlace;
  readonly contents: FolderContents<DecodedImage>;
};

export interface DockFoldersController {
  /** In their order. Undefined until it is known where they are. */
  readonly folders: readonly DockFolder[] | undefined;
  readonly onOpenItem: (folder: DockFolder, name: string | Uint8Array) => void;
  readonly onOpenFolder: (folder: DockFolder) => void;
  readonly onView: (folder: DockFolder, view: FolderView) => void;
  readonly onRemove: (folder: DockFolder) => void;
}

interface Followed extends Pick<DockFolder, "place" | "contents"> {
  readonly end: () => void;
}

//
// Constants.
//

/** The dock comes whole, and does not wait longer than this for a disk that does not answer. */
const PATIENCE_MS = 1000;

//
// Controller.
//

/** `isFull`: the icons are drawn smaller than chosen, which the dock's service says. */
export const useDockFolders = controller(function useDockFolders(isFull: boolean): DockFoldersController {
  const { folders: kept, foldersNow, onFolderView, onFolderKeep, size, isHiding, settingsNow, onSet, onTrashKeep } = useDockSettings();
  const standard = useSystemValue(systemFolders.standard);
  const [hasWaited, setHasWaited] = useState(false);

  useEffect(() => {
    const timer = setTimeout(() => setHasWaited(true), PATIENCE_MS);
    return () => clearTimeout(timer);
  }, []);

  const places = standard.kind === "value" ? standard.value : undefined;
  const isKnown = standard.kind !== "unknown" || hasWaited;
  // By where each is: the first of two at one place.
  const byPlace = useMemo(() => {
    const found = new Map<string, KeptFolder>();
    for (const folder of kept ?? []) {
      const at = placeOf(folder, places);
      if (at !== undefined && !found.has(at)) {
        found.set(at, folder);
      }
    }
    return found;
  }, [kept, places]);
  const followed = useFollowed([...byPlace.keys()]);

  // Only while it is known where the standard ones are: by its path alone, one of them would be there a second
  // time, or stay as it is let go.
  useFoldersService({
    folders: places && kept,
    foldersNow,
    onKeep: (path, isKept) => onFolderKeep(places, path, isKept),
    size,
    isHiding,
    isFull,
    settingsNow,
    onSet,
    onTrash: report => {
      setTrashReport(report);
      if (report) {
        onTrashKeep(report);
      }
    },
  });

  const here = [...byPlace].map(([at, folder]) => ({ folder, its: followed.get(at) }));
  const isRead = isKnown && kept && here.every(({ its }) => its && its.contents.now().kind !== "pending");
  const report = (error: Error) => log(`[dock] a file could not be opened: ${error.name}`);

  return {
    folders: isRead || (kept && hasWaited)
      ? here.flatMap(({ folder, its }) => (its && its.contents.now().kind !== "missing" ? [{ ...folder, place: its.place, contents: its.contents }] : []))
      : undefined,
    onOpenItem: ({ place }, name) => {
      void openItem(place, name).catch(report);
      leaveDock();
    },
    onOpenFolder: ({ place }) => {
      void openPlace(place).catch(report);
      leaveDock();
    },
    onView: ({ id }, view) => onFolderView(id, view),
    onRemove: ({ place }) => void onFolderKeep(places, place.fromHome, false),
  };
});

/** What is in each of the folders at these places (`placeOf`), followed from one list to the next. Whoever uses
 *  it draws again when one of them is read first, goes or comes back. */
function useFollowed(places: readonly string[]): ReadonlyMap<string, Followed> {
  const held = useRef<ReadonlyMap<string, Followed>>(new Map());
  const [, setDrawn] = useState(0);
  const key = JSON.stringify(places);

  useEffect(() => {
    const before = held.current;
    held.current = new Map(places.map(at => [at, before.get(at) ?? follow(at, () => setDrawn(n => n + 1))]));
    before.forEach((folder, at) => {
      if (!held.current.has(at)) {
        folder.end();
      }
    });
    setDrawn(n => n + 1);
  }, [key]);

  useEffect(() => () => {
    held.current.forEach(folder => folder.end());
    held.current = new Map();
  }, []);

  return held.current;
}

function follow(at: string, onKind: () => void): Followed {
  const place = folderPlace(Buffer.from(at, "latin1"));
  const contents = folderContents<DecodedImage>(place.path, (wanted, signal) => pictureOf(place, wanted, signal), (path, onReading) => followFolder(path, onReading, filesFolder()));
  let kind = contents.now().kind;
  const stop = contents.subscribe(() => {
    const now = contents.now().kind;
    if (now !== kind) {
      kind = now;
      onKind();
    }
  });
  return {
    place,
    contents,
    end: () => {
      stop();
      contents.end();
    },
  };
}

/** Decoded by the system's helper, in a sandbox made for that one file, and never in the desktop. */
async function pictureOf(place: FolderPlace, { item, side }: ItemPicture, signal: AbortSignal): Promise<DecodedImage | undefined> {
  const { constants } = process.getBuiltinModule("node:fs");
  const { open } = process.getBuiltinModule("node:fs/promises");
  const format = pictureFormat(Buffer.from(item.name).toString());
  if (!format || signal.aborted) {
    return undefined;
  }
  const directory = await open(place.path, constants.O_RDONLY | constants.O_DIRECTORY);
  const opened = await openRegularFile(directory, item.name).finally(() => directory.close());
  if (opened.kind !== "opened") {
    return undefined;
  }
  try {
    if (signal.aborted) {
      return undefined;
    }
    const read = await readPicture({ file: opened.file, size: { width: side, height: side }, fit: "contain", formats: [format], isBackground: true, signal });
    return read.kind === "picture" ? read.image : undefined;
  } finally {
    await opened.file.close();
  }
}
