// The app grid launcher's three grid candidates (T204), drawn over the desktop prototype's screen
// (1440 by 900, the menu bar 28 pt, the dock's top 76 pt above the bottom, its dots included):
// - `full` (A, after Launchpad): the whole screen, the menu bar and the dock included, under the
//   popup material and a 40 pt blur; a small search field at the top; 7 by 5 tiles of 80 pt icons
//   a page; typing filters the grid in place.
// - `panel` (B, after Windows 11's Start and ChromeOS's launcher): a plate of the popup material
//   over the dock, 544 by 476, the rest of the screen untouched; a field across its top; 5 by 4
//   tiles of 48 pt icons a page; typing filters in place.
// - `overview` (C, after GNOME's overview): the screen under the menu bar, which stays, under A's
//   material (GNOME's is always dark; ours follows the appearance); a large search field at the top that is the same surface as the grid; 6 by 4
//   tiles a page (GNOME's choice for a 16:10 screen); typing replaces the grid by the results,
//   headed Apps, where the quick launcher's other results (T143) would follow.
// In all three: the keyboard has a place at once (the first app selected); the arrows move it
// over rows and columns, Page Up and Page Down turn pages; Return opens the selected app (or
// group); typing filters, Backspace takes a letter back; Escape closes an open group, then clears
// the text, then leaves; a press on an app opens it, a press anywhere that is not the launcher's
// leaves (in A and C, its empty space; in B, outside the plate). It appears and goes without
// motion; a tile changes under the pointer only with the canvas's Pointer knob (appTile.tsx).
import { useLayoutEffect, useMemo, useRef, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { search } from "@rouge-kit/icons";
import { native, type HostNode, type KeyDownEvent } from "@rouge-kit/react";
import { Column, TextInput } from "@rouge-kit/components";
import { itemsFor, type AppSet, type LauncherApp } from "./apps.ts";
import { AppGrid } from "./appGrid.tsx";
import type { AppTileSize } from "./appTile.tsx";
import { FolderPanel } from "./folderPanel.tsx";
import { GRID_KEYS, moveInGrid, pageCount, pageOf, type GridKey } from "./gridNavigation.ts";
import { PageDots } from "./pageDots.tsx";
import { strings } from "./strings.ts";

//
// Types.
//

export type GridLauncherDesign = "full" | "panel" | "overview";

interface Shape {
  readonly size: AppTileSize;
  readonly columns: number;
  readonly rows: number;
  readonly gap: readonly [number, number];
  /** A group's columns when it is open. */
  readonly folderColumns: number;
}

//
// Constants.
//

const SHAPE: Record<GridLauncherDesign, Shape> = {
  full: { size: "large", columns: 7, rows: 5, gap: [16, 12], folderColumns: 4 },
  panel: { size: "small", columns: 5, rows: 4, gap: [8, 8], folderColumns: 3 },
  overview: { size: "large", columns: 6, rows: 4, gap: [40, 16], folderColumns: 4 },
};

/** A cell's width and height (appTile.tsx), for the empty grid's room. */
const CELL: Record<AppTileSize, { readonly w: number; readonly h: number }> = { small: { w: 96, h: 88 }, large: { w: 136, h: 124 } };

const KEYS = [...GRID_KEYS, "Enter", "Escape", "Backspace", "*"];

//
// Props.
//

interface AppLauncherProps {
  readonly design: GridLauncherDesign;
  readonly set: AppSet;
  readonly showsPointer?: boolean;
  /** Cases only: what it opens with. */
  readonly initialQuery?: string;
  readonly initialSelected?: number;
  readonly initialFolder?: string;
  readonly testID: string;
  readonly onOpen: (app: LauncherApp) => void;
  readonly onClose: () => void;
}

//
// Style.
//

// The press area that leaves: the whole screen in A, under the menu bar in C (both hold the
// launcher, so that a press on their empty space leaves), an invisible one under B's plate (a
// sibling, so that a press on the plate between its parts does not leave).
const Backdrop = tiwi.view`
  absolute
  start-0
  end-0
  bottom-0
  flex
  flex-col
  items-center

  ${{
    design: {
      full: `
        top-0
        pt-12
        bg-frosted-1
        backdrop-blur-[40px]
      `,
      panel: `
        top-0
      `,
      overview: `
        top-7
        pt-8
        bg-frosted-1
        backdrop-blur-[40px]
      `,
    },
  }}
`;

const Plate = tiwi(Column)`
  items-center

  ${{
    design: {
      full: `
        gap-10
      `,
      panel: `
        absolute
        bottom-[84px]
        start-[448px]
        w-[544px]
        gap-4
        p-4
        rounded-[18px]
        corner-continuous
        bg-frosted-2
        backdrop-blur-popup
        border-hairline
        border-line-1
        shadow-floating
      `,
      overview: `
        gap-8
      `,
    },
  }}
`;

const FieldBox = tiwi.view`
  ${{
    design: {
      full: `w-60`,
      panel: `w-full`,
      overview: `w-80`,
    },
  }}
`;

// What takes the keyboard: the grid and its pages, focused when the launcher opens.
const Keys = tiwi(Column)`
  relative
  items-center

  ${{
    design: {
      full: `gap-6`,
      panel: `gap-3`,
      overview: `gap-6`,
    },
  }}
`;

const Heading = tiwi.text`
  self-start
  text-sm
  font-semibold
  text-secondary
`;

const Empty = tiwi(Column)`
  items-center
  justify-center
  gap-1
`;

const EmptyTitle = tiwi.text`
  text-base
  text-secondary
  text-center
`;

const EmptyHint = tiwi.text`
  text-xs
  text-tertiary
  text-center
`;

//
// Component.
//

export const AppLauncher: FC<AppLauncherProps> = props => {
  const { design, set, showsPointer, initialQuery = "", initialSelected = 0, initialFolder, testID, onOpen, onClose } = props;
  const shape = SHAPE[design];
  const [query, setQuery] = useState(initialQuery);
  const [selected, setSelected] = useState(initialSelected);
  const [folderId, setFolderId] = useState(initialFolder);
  const [inFolder, setInFolder] = useState(0);
  const keys = useRef<HostNode>(null);
  const items = useMemo(() => itemsFor(set, query), [set, query]);
  const at = items.length === 0 ? -1 : Math.min(Math.max(selected, 0), items.length - 1);
  const grid = { columns: shape.columns, rows: shape.rows, count: items.length };
  const page = at < 0 ? 0 : pageOf(at, grid);
  const folderItem = folderId === undefined ? undefined : set.items.find(i => i.kind === "folder" && i.folder.id === folderId);
  const folder = folderItem?.kind === "folder" ? folderItem.folder : undefined;
  const isFiltering = query.trim() !== "";
  const area = { w: shape.columns * CELL[shape.size].w + (shape.columns - 1) * shape.gap[0], h: shape.rows * CELL[shape.size].h + (shape.rows - 1) * shape.gap[1] };

  // The keyboard's place, in the frame the launcher appears in.
  useLayoutEffect(() => {
    if (keys.current) {
      native.focus(keys.current);
    }
  }, []);

  const filter = (text: string) => {
    setQuery(text);
    setSelected(0);
    setFolderId(undefined);
  };

  const activate = (index: number) => {
    const item = items[index];
    if (!item) {
      return;
    }
    if (item.kind === "folder") {
      setSelected(index);
      setFolderId(item.folder.id);
      setInFolder(0);
    } else {
      onOpen(item.app);
    }
  };

  const escape = () => {
    if (folder) {
      setFolderId(undefined);
    } else if (query !== "") {
      filter("");
    } else {
      onClose();
    }
  };

  const onKey = (e: KeyDownEvent) => {
    if (e.key === "Escape") {
      escape();
    } else if (e.key === "Enter") {
      if (folder) {
        const app = folder.apps[inFolder];
        if (app) {
          onOpen(app);
        }
      } else {
        activate(at);
      }
    } else if ((GRID_KEYS as readonly string[]).includes(e.key)) {
      if (folder) {
        const count = folder.apps.length;
        setInFolder(moveInGrid(inFolder, e.key as GridKey, { columns: shape.folderColumns, rows: Math.ceil(count / shape.folderColumns), count }));
      } else if (at >= 0) {
        setSelected(moveInGrid(at, e.key as GridKey, grid));
      }
    } else if (e.key === "Backspace") {
      if (!folder && query !== "") {
        filter(query.slice(0, -1));
      }
    } else if (e.key.length === 1) {
      filter(query + e.key);
    }
  };

  const plate = (
    <Plate
      role="dialog"
      aria-label={strings.apps}
      focusable={false}
      testID={testID}
      $design={design}
    >
      <FieldBox role="none" $design={design}>
        <TextInput
          label={strings.searchApps}
          placeholder={design === "overview" ? strings.typeToSearch : strings.search}
          value={query}
          spelling="off"
          leading={search}
          isClearable
          size={design === "panel" ? "regular" : "large"}
          testID={`${testID}-search`}
          onChange={filter}
          onSubmit={() => activate(at)}
          onCancel={escape}
        />
      </FieldBox>
      <Keys ref={keys} role="group" focusable keys={KEYS} onKeyDown={onKey} testID={`${testID}-keys`} $design={design}>
        {design === "overview" && isFiltering && items.length > 0 ? <Heading role="heading">{strings.appResults}</Heading> : null}
        {items.length === 0 ? (
          <Empty role="none" style={{ w: area.w, h: area.h }} testID={`${testID}-empty`}>
            <EmptyTitle>{strings.noMatch(query)}</EmptyTitle>
            {design === "overview" ? <EmptyHint>{strings.noMatchHint}</EmptyHint> : null}
          </Empty>
        ) : (
          <AppGrid
            items={items}
            columns={shape.columns}
            rows={shape.rows}
            size={shape.size}
            gap={shape.gap}
            page={page}
            selected={folder ? -1 : at}
            showsPointer={showsPointer}
            testID={`${testID}-grid`}
            onOpen={activate}
          />
        )}
        {folder ? (
          <FolderPanel
            folder={folder}
            size={shape.size}
            columns={shape.folderColumns}
            selected={inFolder}
            area={area}
            showsPointer={showsPointer}
            testID={`${testID}-folder`}
            onOpen={i => {
              const app = folder.apps[i];
              if (app) {
                onOpen(app);
              }
            }}
            onClose={() => setFolderId(undefined)}
          />
        ) : null}
        <PageDots page={page} count={pageCount(grid)} testID={`${testID}-pages`} onPage={p => setSelected(p * shape.columns * shape.rows)} />
      </Keys>
    </Plate>
  );

  return design === "panel" ? (
    <>
      <Backdrop role="none" focusable={false} testID={`${testID}-backdrop`} onPress={onClose} $design={design} />
      {plate}
    </>
  ) : (
    <Backdrop role="none" focusable={false} testID={`${testID}-backdrop`} onPress={onClose} $design={design}>
      {plate}
    </Backdrop>
  );
};
