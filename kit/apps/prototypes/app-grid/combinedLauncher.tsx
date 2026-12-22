// The combined launcher (T219, asked for by the owner after T204 and T143): the app grid's panel
// (candidate B) with the quick launcher's large field at its top, the one way to find an app or a
// file. Built from both candidates' parts: the field, the search with its rules and the results
// list are the quick launcher's (launcher/), the grid, its pages and the group are the app grid's.
//
// Its numbers: 560 by 488 pt (B's plate was 544 by 476): the field 56 pt with 22 pt text (the
// quick launcher's A), a hairline, then a body of a fixed 432 pt that holds either the grid (5 by 4
// cells of 96 by 88, 8 pt apart: 512 by 376, with 16 pt above, the page dots 12 pt under it and
// 12 pt below) or the results list at the same height, so the panel does not change size while
// typing. Its place: centered above the dock, 8 pt clear of the dock's top (76 pt above the
// bottom, its dots included), when opened from the dock's Apps button; in the middle of the
// screen when opened by a key or when the dock hides itself.
//
// The keyboard (kit/design/app-grid.md, "The combined launcher"): the field has the focus from
// the first frame and keeps it; the grid's and the results' selections are drawn, not focused.
// - Nothing typed: nothing is selected (Return opens nothing) unless the canvas's switch selects
//   the first app. Down, Left, Right or Home select the page's first app; then the arrows move over
//   the grid, and Up from its top row gives the selection back to the field. Page Up and Page Down
//   turn pages; Return opens the app or the group; Escape closes a group, then the launcher.
// - Typed: the results replace the grid, their first row selected (the quick launcher's rules:
//   the list on screen when a key is pressed is the list the key acts on; one character finds
//   apps only). Up and Down move in the results, Tab and Shift-Tab between sections; Left, Right,
//   Home and End are the caret's; Return opens; Escape clears the text, back to the grid.
// - A press on a tile or a row opens it; a press outside the panel leaves.
// It appears complete in its first frame, without motion; nothing changes under the pointer.
import { useLayoutEffect, useMemo, useRef, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { KeyDownEvent } from "@rouge-kit/react";
import { Column } from "@rouge-kit/components";
import { LauncherField } from "../launcher/launcherField.tsx";
import { LauncherResults } from "../launcher/launcherResults.tsx";
import { itemsOf, LAUNCHER_KEYS, useLauncher, type OpenAction } from "../launcher/useLauncher.ts";
import { strings as launcherStrings } from "../launcher/strings.ts";
import type { AppSet } from "./apps.ts";
import { AppGrid } from "./appGrid.tsx";
import { gridAppOf, searchAppsOf } from "./combinedApps.ts";
import { FolderPanel } from "./folderPanel.tsx";
import { GRID_KEYS, moveInGrid, pageCount, pageOf, type GridKey } from "./gridNavigation.ts";
import { PageDots } from "./pageDots.tsx";

//
// Types.
//

/** Where it opens: above the dock (from the dock's button), or in the middle of the screen. */
export type CombinedPlace = "dock" | "middle";

//
// Constants.
//

const COLUMNS = 5;
const ROWS = 4;
const FOLDER_COLUMNS = 3;
const PER_PAGE = COLUMNS * ROWS;
/** The grid's room: 5 by 4 cells of 96 by 88, 8 pt apart. */
const AREA = { w: 512, h: 376 };
/** The body under the field, the same for the grid and the results. */
const BODY_H = 432;

/** The keys the field gives to the launcher while it is empty: the launcher's and the grid's. */
const EMPTY_KEYS = [...new Set([...LAUNCHER_KEYS, ...GRID_KEYS])];

//
// Props.
//

interface CombinedLauncherProps {
  readonly set: AppSet;
  readonly place: CombinedPlace;
  /** The canvas's switch: the first app is selected when it opens (Return opens it). */
  readonly shouldSelectFirst?: boolean;
  /** The files' answer comes this long after the apps' (0: in the same picture). */
  readonly fileDelayMs: number;
  /** The live launcher's field takes the focus; the pictures' do not. */
  readonly isLive?: boolean;
  /** Cases only: what it opens with. */
  readonly initialQuery?: string;
  readonly initialSelected?: number;
  readonly initialFolder?: string;
  readonly testID: string;
  readonly onOpen: (name: string, action: OpenAction) => void;
  readonly onClose: () => void;
}

//
// Style.
//

// The press area that leaves: an invisible sibling under the plate, so that a press on the plate
// between its parts does not leave.
const Backdrop = tiwi.view`
  absolute
  inset-0
`;

const Plate = tiwi(Column)`
  absolute
  start-[440px]
  w-[560px]
  overflow-hidden
  rounded-[18px]
  corner-continuous
  bg-frosted-2
  backdrop-blur-popup
  border-hairline
  border-line-1
  shadow-floating

  ${{
    place: {
      dock: `bottom-[84px]`,
      middle: `top-[206px]`,
    },
  }}
`;

const Divider = tiwi.view`
  w-full
  h-[0.5px]
  shrink-0
  bg-line-1
`;

const Body = tiwi(Column)`
  w-full
  h-[432px]
  shrink-0
`;

const GridBox = tiwi(Column)`
  w-full
  items-center
  gap-3
  pt-4
`;

// The grid's area: what an open group lies over.
const GridArea = tiwi.view`
  relative
  w-[512px]
  h-[376px]
`;

const Empty = tiwi(Column)`
  w-full
  h-full
  items-center
  justify-center
`;

const EmptyText = tiwi.text`
  text-sm
  text-tertiary
`;

//
// Component.
//

export const CombinedLauncher: FC<CombinedLauncherProps> = props => {
  const { set, place, shouldSelectFirst, fileDelayMs, isLive, initialQuery, initialSelected, initialFolder, testID, onOpen, onClose } = props;
  const rest = shouldSelectFirst ? 0 : -1;
  const [selected, setSelected] = useState(initialSelected ?? rest);
  const [page, setPage] = useState(initialSelected === undefined ? 0 : Math.floor(initialSelected / PER_PAGE));
  const [folderId, setFolderId] = useState(initialFolder);
  const [inFolder, setInFolder] = useState(0);
  const apps = useMemo(() => searchAppsOf(set), [set]);

  const l = useLauncher({
    emptyShows: "nothing",
    fileDelayMs,
    apps,
    onOpen: o => onOpen(o.item.kind === "app" ? gridAppOf(set, o.item.id)?.name ?? o.item.title : o.item.title, o.action),
    onClose,
  });

  // The text the screen shows: the keys act on its list (the grid while it is empty).
  const shownText = useRef(l.text);
  useLayoutEffect(() => {
    shownText.current = l.text;
  }, [l.text]);
  useLayoutEffect(() => {
    if (initialQuery) {
      l.setText(initialQuery);
    }
  }, []);

  const items = set.items;
  const grid = { columns: COLUMNS, rows: ROWS, count: items.length };
  const folderItem = folderId === undefined ? undefined : items.find(i => i.kind === "folder" && i.folder.id === folderId);
  const folder = folderItem?.kind === "folder" ? folderItem.folder : undefined;

  const change = (text: string) => {
    l.setText(text);
    setSelected(rest);
    setPage(0);
    setFolderId(undefined);
  };

  const select = (index: number) => {
    setSelected(index);
    if (index >= 0) {
      setPage(pageOf(index, grid));
    }
  };

  const activate = (index: number) => {
    const item = items[index];
    if (item?.kind === "folder") {
      select(index);
      setFolderId(item.folder.id);
      setInFolder(0);
    } else if (item) {
      onOpen(item.app.name, "open");
    }
  };

  const gridKey = (k: GridKey) => {
    if (folder) {
      const count = folder.apps.length;
      setInFolder(moveInGrid(inFolder, k, { columns: FOLDER_COLUMNS, rows: Math.ceil(count / FOLDER_COLUMNS), count }));
    } else if (selected < 0) {
      // From the field: into the grid at the page's first app; the pages turn without a selection.
      const last = pageCount(grid) - 1;
      if (k === "PageDown" || k === "PageUp") {
        setPage(Math.max(0, Math.min(last, page + (k === "PageDown" ? 1 : -1))));
      } else if (k === "End") {
        select(items.length - 1);
      } else if (k !== "ArrowUp") {
        select(k === "Home" ? 0 : Math.min(items.length - 1, page * PER_PAGE));
      }
    } else if (k === "ArrowUp" && (selected % PER_PAGE) < COLUMNS) {
      // Up from the top row: back to the field.
      setSelected(-1);
    } else {
      select(moveInGrid(selected, k, grid));
    }
  };

  const onKey = (e: KeyDownEvent) => {
    if (shownText.current !== "") {
      if (e.key === "Escape") {
        change("");
      } else {
        l.onKey(e);
      }
    } else if (e.key === "Escape") {
      if (folder) {
        setFolderId(undefined);
      } else {
        onClose();
      }
    } else if (e.key === "Enter") {
      if (folder) {
        const app = folder.apps[inFolder];
        if (app) {
          onOpen(app.name, "open");
        }
      } else if (selected >= 0) {
        activate(selected);
      }
    } else if ((GRID_KEYS as readonly string[]).includes(e.key)) {
      gridKey(e.key as GridKey);
    }
  };

  const results = itemsOf(l.answer.sections);
  const isTyped = l.text.trim() !== "";
  const saysNone = isTyped && results.length === 0 && l.answer.isComplete;

  return (
    <>
      <Backdrop role="none" focusable={false} testID={`${testID}-backdrop`} onPress={onClose} />
      <Plate role="dialog" aria-label={launcherStrings.launcher} focusable={false} testID={testID} $place={place}>
        <LauncherField
          design="center"
          value={l.text}
          label={launcherStrings.search}
          shouldAutoFocus={isLive}
          keys={l.text === "" ? EMPTY_KEYS : LAUNCHER_KEYS}
          testID={`${testID}-field`}
          onChangeText={change}
          onKey={onKey}
        />
        <Divider role="none" />
        <Body role="none">
          {l.text === "" ? (
            <GridBox role="none">
              <GridArea role="none">
                <AppGrid
                  items={items}
                  columns={COLUMNS}
                  rows={ROWS}
                  size="small"
                  gap={[8, 8]}
                  page={page}
                  selected={folder ? -1 : selected}
                  testID={`${testID}-grid`}
                  onOpen={activate}
                />
                {folder ? (
                  <FolderPanel
                    folder={folder}
                    size="small"
                    columns={FOLDER_COLUMNS}
                    selected={inFolder}
                    area={AREA}
                    testID={`${testID}-folder`}
                    onOpen={i => {
                      const app = folder.apps[i];
                      if (app) {
                        onOpen(app.name, "open");
                      }
                    }}
                    onClose={() => setFolderId(undefined)}
                  />
                ) : null}
              </GridArea>
              <PageDots
                page={page}
                count={pageCount(grid)}
                testID={`${testID}-pages`}
                onPage={p => {
                  setPage(p);
                  setSelected(-1);
                }}
              />
            </GridBox>
          ) : saysNone ? (
            <Empty role="none"><EmptyText testID={`${testID}-none`}>{launcherStrings.noResults}</EmptyText></Empty>
          ) : results.length === 0 ? null : (
            <LauncherResults
              design="center"
              label={launcherStrings.results}
              seq={l.answer.seq}
              sections={l.answer.sections}
              selectedId={l.selectedId}
              height={BODY_H}
              testID={`${testID}-results`}
              onPress={l.openRow}
            />
          )}
        </Body>
      </Plate>
    </>
  );
};
