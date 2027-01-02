import { useContext, useLayoutEffect, useRef, useState, type FC, type ReactNode, type RefObject } from "react";
import { SelectAll, useCommandHandler } from "@rouge-kit/commands";
import { Column, Icon, Row, type ItemEdit, type TableSort } from "@rouge-kit/components";
import { useLocale, type Text } from "@rouge-kit/intl";
import { Image, native, useDisplayScale, useViewSize, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Open } from "./commands.ts";
import { childPath, columnPaths, isLookOnly } from "./accountPlaces.ts";
import { fileGlyph, type FolderSigns } from "./fileIcon.ts";
import { FilesColumn } from "./filesColumn.tsx";
import { useHoldListing } from "./listingHold.ts";
import type { ClipboardActions, TrashActions } from "./filesMenu.tsx";
import type { FolderEntry, FolderSnapshot } from "./folderCache.ts";
import { FolderCacheContext } from "./useFolder.ts";
import type { NavigationController } from "./useNavigation.ts";
import type { OpenFolder } from "./useOpenRow.ts";
import { TRASH_PATH } from "./trashPath.ts";
import { useVisiblePictures } from "./useVisiblePictures.ts";

//
// Constants.
//

// The width of Pane and Details. Two fit beside the sidebar at minimum size.
const PANE_WIDTH = 235;

//
// Props.
//

export interface FilesColumnsProps {
  readonly path: string;
  readonly contentKey?: string;
  readonly title: Text;
  readonly snapshot: FolderSnapshot | undefined;
  readonly rows: readonly FolderEntry[];
  readonly byName: ReadonlyMap<string, FolderEntry>;
  readonly selected: readonly string[];
  readonly reveal?: string;
  readonly entry: FolderEntry | undefined;
  readonly sort: TableSort;
  readonly edit: ItemEdit | undefined;
  readonly isBusy?: boolean;
  readonly hasFileOpening: boolean;
  readonly signs?: FolderSigns;
  readonly emptyContent: ReactNode;
  readonly activePaneRef: RefObject<HostNode | null>;
  readonly trash?: TrashActions;
  readonly clipboard?: ClipboardActions;
  readonly testID: string;
  readonly onSelect: (keys: string[]) => void;
  readonly canOpen: (keys: readonly string[]) => boolean;
  readonly onOpen: (keys: readonly string[]) => void;
  readonly canOpenWith: (keys: readonly string[]) => boolean;
  readonly onOpenWith: (keys: readonly string[]) => void;
  readonly onOpenIn: (keys: readonly string[], folder: OpenFolder) => void;
  readonly onRename: ((keys: readonly string[]) => void) | undefined;
  readonly onRenameSelection: (() => void) | undefined;
  readonly onVisit: NavigationController["go"];
}

//
// Style.
//

const Strip = tiwi.scroll`
  w-full
  grow
  min-h-0
`;

const Trail = tiwi(Row)`
  min-w-full
  h-full
  shrink-0
`;

const Pane = tiwi(Column)`
  w-[235px]
  h-full
  shrink-0
  py-2
  border-e
  border-line-0
`;

const Details = tiwi(Column)`
  w-[235px]
  grow
  h-full
  shrink-0
  items-center
  gap-3
  px-4
  pt-10
`;

const Preview = tiwi(Image)`
  w-full
  h-[160px]
`;

const Name = tiwi.text`
  w-full
  whitespace-normal
  text-center
  font-medium
`;

//
// Component.
//

export const FilesColumns: FC<FilesColumnsProps> = props => {
  const {
    path, contentKey, title, snapshot, rows, byName, selected, reveal, entry, sort, edit, isBusy,
    emptyContent, hasFileOpening, signs,
    activePaneRef, trash, clipboard, testID, onSelect, canOpen, onOpen, canOpenWith, onOpenWith, onOpenIn, onRename, onRenameSelection, onVisit,
  } = props;
  const { direction } = useLocale();
  const strip = useRef<HostNode>(null);
  const width = useViewSize(strip)?.width;
  const visible = width ? Math.ceil(width / PANE_WIDTH) : 6;
  const [first, setFirst] = useState<number>();
  const last = useRef<HostNode>(null);
  // The panes' room after a press took those to the right away: the strip stays under the pointer
  // until the next navigation.
  const [room, setRoom] = useState<{ from: string; path: string; panes: number }>();
  if (room && room.path !== path && room.from !== path) {
    setRoom(undefined);
  }
  const isByKey = useRef(false);
  const [focusedPane, setFocusedPane] = useState<string>();
  // A delayed arrow must not reach a new pane mounted at the same path.
  const neighbors = new Map<string, () => void>();
  // Home's Trash is the Trash view and has no column: the two folders in it are never shown.
  const isFolder = entry?.kind === "directory" && childPath(path, entry.name) !== TRASH_PATH;
  const folder = isFolder ? entry.name : undefined;
  const paths = columnPaths(path);
  const depth = paths.length - 1;
  if (folder) {
    paths.push(childPath(path, folder));
  }

  const cache = useContext(FolderCacheContext);
  const scale = useDisplayScale();
  const { picture, onRowsInView } = useVisiblePictures(cache, {
    snapshot, size: { width: Math.ceil((PANE_WIDTH - 32) * scale), height: Math.ceil(160 * scale) },
  }, path, byName);
  const file = entry?.kind === "file" ? entry : undefined;
  const pixels = file && picture(file);
  useLayoutEffect(() => {
    onRowsInView(file ? [file.name] : []);
  }, [file, onRowsInView]);

  const panes = paths.length + (entry && entry.kind !== "directory" ? 1 : 0);
  const visit: NavigationController["go"] = (target, keys) => {
    if (!isBusy) {
      // An arrow moves the strip as it always has: it must bring the column it goes to into view.
      setRoom(isByKey.current ? undefined : { from: path, path: target, panes });
      onVisit(target, keys);
    }
  };
  const canAct = !edit && !isBusy;
  // With the keyboard in another column than the window's folder, Paste would go elsewhere than there.
  useHoldListing(focusedPane !== undefined && focusedPane !== path && paths.includes(focusedPane));
  const move = (index: number) => {
    const target = paths[index];
    if (!canAct || target === undefined) {
      return;
    }
    if (target === path) {
      if (activePaneRef.current) {
        void native.focusFirst(activePaneRef.current);
      }
    } else if (index > depth && folder) {
      onOpen([folder]);
    } else {
      isByKey.current = true;
      neighbors.get(target)?.();
      isByKey.current = false;
    }
  };
  // A folder shows its pane on selection, and Open moves into it. Files go to their apps.
  const openRows = (keys: readonly string[]) => {
    if (keys.length === 1 && keys[0] === folder) {
      move(depth + 1);
    } else {
      onOpen(keys);
    }
  };
  useCommandHandler(Open, () => openRows(selected), { isEnabled: canAct && canOpen(selected) });
  useCommandHandler(SelectAll, () => onSelect(rows.map(row => row.name)), { isEnabled: canAct && rows.length > 0 });

  // A selection reveals the next pane without taking focus.
  useLayoutEffect(() => {
    const pane = last.current ?? activePaneRef.current;
    if (pane) {
      native.reveal(pane);
    }
  }, [path, contentKey, entry?.name, entry?.kind, width, activePaneRef]);
  // Only a visit moves the keyboard: to the column of the folder it came to.
  const focused = useRef(path);
  useLayoutEffect(() => {
    if (focused.current !== path && activePaneRef.current) {
      focused.current = path;
      void native.focusFirst(activePaneRef.current);
    }
  }, [path, activePaneRef]);
  const kept = room?.path === path && room.panes > panes ? room.panes * PANE_WIDTH : 0;

  return (
    <Strip
      ref={strip}
      horizontal
      testID={testID}
      onScroll={depth > visible ? ({ x }) => setFirst(Math.floor(x / PANE_WIDTH)) : undefined}
    >
      <Trail role="none" testID={`${testID}-trail`} style={kept ? { w: kept } : undefined}>
        {paths.map((place, index) => {
          // A deep path must not open every ancestor before its current
          // folder. Keep the end and a spare pane beside the scrolled area.
          if (index < depth - visible && (first === undefined || index < first - 1 || index > first + visible)) {
            return <Pane key={place} role="none" />;
          }
          return (
            <Pane
              key={place}
              ref={place === path ? activePaneRef : index > depth ? last : undefined}
              role="none"
              testID={`${testID}-${index}-pane`}
              onFocusWithin={hasFocus => setFocusedPane(current => hasFocus ? place : current === place ? undefined : current)}
              keys={edit ? undefined : ["ArrowLeft", "ArrowRight"]}
              onKeyDown={event => {
                if (!event.shift && !event.cmd && !event.ctrl && !event.alt) {
                  const next = direction === "rtl" ? "ArrowLeft" : "ArrowRight";
                  move(index + (event.key === next ? 1 : -1));
                }
              }}
            >
              <FilesColumn
                ref={enter => {
                  if (enter) {
                    neighbors.set(place, enter);
                  } else {
                    neighbors.delete(place);
                  }
                }}
                path={place}
                parent={index > depth ? { path, snapshot } : undefined}
                child={paths[index + 1]?.slice(paths[index + 1].lastIndexOf("/") + 1)}
                current={place !== path ? undefined : {
                  contentKey: contentKey ?? path, title, rows, byName, selected, reveal, edit, emptyContent, trash, clipboard,
                  hasListFocus: focusedPane === path, canOpen, canOpenWith, onOpenWith, onRename, onRenameSelection,
                  onOpen: keys => {
                    if (canAct) {
                      openRows(keys);
                    }
                  },
                  onSelect: isBusy ? undefined : onSelect,
                }}
                sort={sort}
                hasFileOpening={hasFileOpening && !isLookOnly(place)}
                signs={signs}
                testID={`${testID}-${index}`}
                onVisit={visit}
                onOpenIn={onOpenIn}
              />
            </Pane>
          );
        })}
        {entry && entry.kind !== "directory" ? (
          <Details ref={last} role="none" testID={`${testID}-details`}>
            {pixels
              ? <Preview source={{ pixels }} fit="contain" isDecorative />
              : <Icon icon={fileGlyph(entry)} size={64} className="text-secondary" />}
            <Name>{entry.label ?? entry.name}</Name>
          </Details>
        ) : undefined}
      </Trail>
    </Strip>
  );
};
