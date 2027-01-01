import { useContext, useEffect, useLayoutEffect, useRef, useState, type FC, type ReactNode, type RefObject } from "react";
import { SelectAll, useCommandHandler } from "@rouge-kit/commands";
import { Column, Icon, Row, type ItemEdit, type TableSort } from "@rouge-kit/components";
import { useLocale, type Text } from "@rouge-kit/intl";
import { Image, native, useDisplayScale, useViewSize, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Open } from "./commands.ts";
import { fileGlyph } from "./fileIcon.ts";
import { FilesColumn } from "./filesColumn.tsx";
import { FilesMenu, type TrashActions } from "./filesMenu.tsx";
import { FilesNeighbor } from "./filesNeighbor.tsx";
import type { FolderEntry, FolderSnapshot } from "./folderCache.ts";
import { FolderCacheContext } from "./useFolder.ts";
import type { NavigationController } from "./useNavigation.ts";
import { useVisiblePictures } from "./useVisiblePictures.ts";

//
// Constants.
//

// The width of Pane and Details. Two fit beside the sidebar at minimum size.
const PANE_WIDTH = 235;

// A run of presses that the renderer counts as a double press ends within this.
const RUN_MS = 500;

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
  readonly entry: FolderEntry | undefined;
  readonly sort: TableSort;
  readonly edit: ItemEdit | undefined;
  readonly isBusy?: boolean;
  readonly hasFileOpening: boolean;
  readonly emptyContent: ReactNode;
  readonly activePaneRef: RefObject<HostNode | null>;
  readonly trash?: TrashActions;
  readonly testID: string;
  readonly onSelect: (keys: string[]) => void;
  readonly canOpen: (keys: readonly string[]) => boolean;
  readonly onOpen: (keys: readonly string[]) => void;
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
    path, contentKey, title, snapshot, rows, byName, selected, entry, sort, edit, isBusy,
    emptyContent, hasFileOpening,
    activePaneRef, trash, testID, onSelect, canOpen, onOpen, onRename, onRenameSelection, onVisit,
  } = props;
  const { direction } = useLocale();
  const strip = useRef<HostNode>(null);
  const width = useViewSize(strip)?.width;
  const visible = width ? Math.ceil(width / PANE_WIDTH) : 6;
  const [first, setFirst] = useState<number>();
  const last = useRef<HostNode>(null);
  const [focus, setFocus] = useState<string>();
  const [focusedPane, setFocusedPane] = useState<string>();
  // A delayed arrow must not reach a new pane mounted at the same path.
  const neighbors = new Map<string, () => void>();
  const folder = entry?.kind === "directory" ? entry.name : undefined;
  const parts = path ? path.split("/") : [];
  const paths = [""];
  for (const part of parts) {
    const parent = paths.at(-1);
    paths.push(parent ? `${parent}/${part}` : part);
  }
  if (folder) {
    paths.push(path ? `${path}/${folder}` : folder);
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

  const visit: NavigationController["go"] = (target, keys) => {
    if (!isBusy) {
      setFocus(target);
      onVisit(target, keys);
    }
  };
  const canAct = !edit && !isBusy;
  const move = (index: number) => {
    const target = paths[index];
    if (!canAct || target === undefined) {
      return;
    }
    if (target === path) {
      if (activePaneRef.current) {
        void native.focusFirst(activePaneRef.current);
      }
    } else if (index > parts.length && folder) {
      setFocus(target);
      onOpen([folder]);
    } else {
      neighbors.get(target)?.();
    }
  };
  // A folder shows its pane on selection, and Open moves into it. Files go to their apps.
  const openRows = (keys: readonly string[]) => {
    if (keys.length === 1 && keys[0] === folder) {
      move(parts.length + 1);
    } else {
      onOpen(keys);
    }
  };
  // A first press can move the panes under the pointer, and a preview scrolls
  // the strip: the second press must not open another row than the first took.
  // What was pressed is kept as rendered, before the event that asks to open.
  const pressed = useRef<{ place: string; key: string; at: number }>(undefined);
  const rendered = useRef<typeof pressed.current>(undefined);
  useLayoutEffect(() => {
    rendered.current = pressed.current;
  });
  const press = (place: string, keys: readonly string[]) => {
    pressed.current = { place, key: keys.join("/"), at: Date.now() };
  };
  const isStray = (place: string, keys: readonly string[]) => {
    const before = rendered.current;
    return !!before && Date.now() - before.at < RUN_MS && (before.place !== place || before.key !== keys.join("/"));
  };
  // A press in another column visits it. Its list stays as it is until a double
  // press could have ended, and the strip as wide: a list made anew counts no
  // second press, and a strip that shrinks moves the row from under it.
  const [held, setHeld] = useState<{ place: string; panes: number }>();
  const panes = paths.length + (entry && !folder ? 1 : 0);
  const focusedNow = useRef(focusedPane);
  focusedNow.current = focusedPane;
  useEffect(() => {
    if (!held) {
      return;
    }
    const timer = setTimeout(() => {
      setHeld(undefined);
      // The keyboard goes on to the list that takes this one's place.
      if (focusedNow.current === held.place) {
        setFocus(held.place);
      }
    }, RUN_MS);
    return () => clearTimeout(timer);
  }, [held]);
  // Open in another column visits it first, then opens in the current one.
  const [wanted, setWanted] = useState<{ place: string; keys: readonly string[] }>();
  // After the visit is committed, the browser's Open included: not a layout effect.
  useEffect(() => {
    if (!wanted) {
      return;
    }
    setWanted(undefined);
    if (wanted.place === path && selected.join("/") === wanted.keys.join("/")) {
      openRows(wanted.keys);
    }
  }, [wanted]);
  useCommandHandler(Open, () => openRows(selected), { isEnabled: canAct && canOpen(selected) });
  useCommandHandler(SelectAll, () => onSelect(rows.map(row => row.name)), { isEnabled: canAct && rows.length > 0 });

  // A selection reveals the next pane without taking focus. Only an
  // accepted visit moves it, once, even when the listing arrives later.
  const hasRoomKept = !!held && held.panes > panes;
  useLayoutEffect(() => {
    const pane = last.current ?? activePaneRef.current;
    if (pane && !hasRoomKept) {
      native.reveal(pane);
    }
  }, [path, contentKey, entry?.name, entry?.kind, width, hasRoomKept]);
  useLayoutEffect(() => {
    if (focus === undefined) {
      return;
    }
    if (focus === path && activePaneRef.current) {
      void native.focusFirst(activePaneRef.current);
    }
    setFocus(undefined);
  }, [focus, path]);

  return (
    <Strip
      ref={strip}
      horizontal
      testID={testID}
      onScroll={parts.length > visible ? ({ x }) => setFirst(Math.floor(x / PANE_WIDTH)) : undefined}
    >
      <Trail role="none">
        {paths.map((place, index) => {
          // A deep path must not open every ancestor before its current
          // folder. Keep the end and a spare pane beside the scrolled area.
          if (index < parts.length - visible && (first === undefined || index < first - 1 || index > first + visible)) {
            return <Pane key={place} role="none" />;
          }
          const isCurrent = place === path && held?.place !== place;
          return (
            <Pane
              key={place}
              ref={place === path ? activePaneRef : index > parts.length ? last : undefined}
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
              {isCurrent ? (
                <FilesMenu
                  byName={byName}
                  open={{ canOpen, onOpen: openRows }}
                  trash={trash}
                  hasListFocus={focusedPane === path}
                  testID={`${testID}-${index}-context`}
                  onRename={onRename}
                  onRenameSelection={onRenameSelection}
                >
                  <FilesColumn
                    contentKey={`${sort.column}/${sort.direction}/${contentKey ?? path}`}
                    title={title}
                    rows={rows}
                    selected={selected}
                    edit={edit}
                    shouldAutoFocus
                    emptyContent={emptyContent}
                    testID={`${testID}-${index}`}
                    isOpenable={key => canOpen([key])}
                    onOpen={keys => {
                      if (canAct && !isStray(place, keys)) {
                        openRows(keys);
                      }
                    }}
                    onSelect={isBusy ? undefined : keys => {
                      press(place, keys);
                      onSelect(keys);
                    }}
                  />
                </FilesMenu>
              ) : (
                <FilesNeighbor
                  ref={enter => {
                    if (enter) {
                      neighbors.set(place, enter);
                    } else {
                      neighbors.delete(place);
                    }
                  }}
                  path={place}
                  parent={index > parts.length ? { path, snapshot } : undefined}
                  child={parts[index]}
                  sort={sort}
                  testID={`${testID}-${index}`}
                  hasFileOpening={hasFileOpening}
                  onVisit={visit}
                  chosen={place === path && !isBusy ? { keys: selected, onSelect } : undefined}
                  onPress={keys => {
                    press(place, keys);
                    setHeld({ place, panes });
                  }}
                  onOpen={keys => {
                    if (canAct && !isStray(place, keys)) {
                      setWanted({ place, keys });
                    }
                  }}
                />
              )}
            </Pane>
          );
        })}
        {entry && !folder ? (
          <Details ref={last} role="none" testID={`${testID}-details`}>
            {pixels
              ? <Preview source={{ pixels }} fit="contain" isDecorative />
              : <Icon icon={fileGlyph(entry)} size={64} className="text-secondary" />}
            <Name>{entry.label ?? entry.name}</Name>
          </Details>
        ) : undefined}
        {held ? Array.from({ length: Math.max(0, held.panes - panes) }, (_, index) => (
          <Pane key={`held-${index}`} role="none" testID={`${testID}-held-${index}`} />
        )) : undefined}
      </Trail>
    </Strip>
  );
};
