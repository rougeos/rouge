// The launcher's panel (D99, kit/design/app-grid.md, section 9): a large field over the apps. With
// nothing typed they are a grid, a page of 5 by 4 at a time; with a text, the list of those it finds.
// The panel is as large with either, so that it never changes under the eye.
//
// The field has the keyboard for as long as the panel is there. What is selected in the grid or the
// list is drawn, not focused:
// - Nothing typed: nothing is selected, and Return does nothing, so that a Return meant for something
//   else starts no app. The arrows go into the grid (gridKeys.ts).
// - Typed: the first one found is selected. Up and Down move; Left, Right, Home and End are the
//   caret's.
// - Return or a press starts the app, and the panel goes. Escape takes the text away, then the panel.
//
// The keys act on what is on the screen (D175): they read what was last drawn. Once the person has
// moved the selection, the list stays as it is until the text changes or the panel goes: an app that
// is installed meanwhile waits, and one that is removed stays.
import { useContext, useLayoutEffect, useMemo, useRef, useState, type FC } from "react";
import { Tr, t } from "@rouge-kit/intl";
import { Column } from "@rouge-kit/components";
import { addWindowSignalListener, SurfaceContext, type KeyDownEvent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { AppGrid } from "./appGrid.tsx";
import { AppResults } from "./appResults.tsx";
import { GRID_KEYS, PER_PAGE, moveInGrid, pageCount, type GridKey } from "./gridKeys.ts";
import { LauncherField } from "./launcherField.tsx";
import { PageDots } from "./pageDots.tsx";
import { foldApps, rankApps } from "./rankApps.ts";
import { useIconsAhead } from "./useIconsAhead.ts";
import { useLauncherApps, type LauncherApp } from "./useLauncherApps.ts";

//
// Types.
//

interface PanelState {
  readonly text: string;
  readonly page: number;
  readonly selectedId: string | undefined;
  /** The apps as they were when the person moved the selection. */
  readonly held: readonly LauncherApp[] | undefined;
}

//
// Constants.
//

const START: PanelState = { text: "", page: 0, selectedId: undefined, held: undefined };
const NO_APPS: readonly LauncherApp[] = [];

const LIST_KEYS = ["ArrowDown", "ArrowUp", "Enter", "Escape"];
const ALL_KEYS = ["Enter", "Escape", ...GRID_KEYS];

//
// Props.
//

interface LauncherPanelProps {
  readonly testID: string;
  readonly onClose: () => void;
}

//
// Style.
//

// The room for the plate's shadow, the same on opposite sides: the middle of the surface is the
// middle of the plate.
const Layout = tiwi(Column)`
  px-[72px]
  py-[96px]
`;

const Plate = tiwi(Column)`
  w-[560px]
  h-[488px]
  overflow-hidden
  rounded-[18px]
  corner-continuous
  bg-chrome
  translucent:bg-material
  border-hairline
  border-line-1
  shadow-floating
`;

const Divider = tiwi.view`
  w-full
  h-[0.5px]
  shrink-0
  bg-line-1
`;

const Pages = tiwi(Column)`
  grow
  w-full
  items-center
  gap-3
  pt-4

  ${{
    noticed: `
      gap-0
      pt-0
    `,
  }}
`;

// As tall as the room over the grid and the one under it, which it takes: nothing else moves by more
// than 12 pt.
const Notice = tiwi.text`
  h-7
  max-w-[512px]
  text-sm
  leading-7
  text-danger
  truncate
`;

const Empty = tiwi(Column)`
  grow
  w-full
  items-center
  justify-center
`;

const EmptyText = tiwi.text`
  text-sm
  text-secondary-material
`;

//
// Component.
//

export const LauncherPanel: FC<LauncherPanelProps> = props => {
  const { testID, onClose } = props;
  const { apps: installed, failed, start } = useLauncherApps();
  useIconsAhead(installed);
  const [state, setState] = useState(START);

  // It starts afresh as its surface loses the keyboard, which it does each time it goes off the screen.
  // That word comes after the last letters typed; the feed's "closed" can be here before them.
  // Opened again and typed into in that very moment, the old letters can still stand before the new ones: the
  // field keeps an edit that is newer than the value it is sent. Nobody's fingers are that fast.
  const surface = useContext(SurfaceContext);
  useLayoutEffect(
    () => (surface ? addWindowSignalListener(({ kind }) => kind === "blur" && setState(START), surface) : undefined),
    [surface],
  );

  const { text, held } = state;
  const isTyped = text.trim() !== "";
  const apps = held ?? installed ?? NO_APPS;
  const folded = useMemo(() => foldApps(apps), [apps]);
  const list = useMemo(() => (isTyped ? rankApps(folded, text) : apps), [apps, folded, isTyped, text]);
  const found = list.findIndex(app => app.id === state.selectedId);
  const selected = isTyped && list.length > 0 ? Math.max(0, found) : found;
  const page = Math.min(state.page, pageCount(list.length) - 1);

  // What was last drawn, for the keys.
  const drawn = useRef({ apps, list, selected, page, text, isTyped });
  useLayoutEffect(() => {
    drawn.current = { apps, list, selected, page, text, isTyped };
  });

  const open = (app: LauncherApp | undefined) => {
    if (app) {
      start(app);
      onClose();
    }
  };

  const onKey = (e: KeyDownEvent) => {
    const now = drawn.current;
    if (e.key === "Escape") {
      if (now.text === "") {
        onClose();
      } else {
        setState(START);
      }
      return;
    }
    if (e.key === "Enter") {
      open(now.list[now.selected]);
      return;
    }
    if (!now.isTyped && now.selected < 0 && (e.key === "PageUp" || e.key === "PageDown")) {
      const to = now.page + (e.key === "PageDown" ? 1 : -1);
      setState(s => ({ ...s, page: Math.max(0, Math.min(pageCount(now.list.length) - 1, to)) }));
      return;
    }
    const to = now.isTyped
      ? Math.max(0, Math.min(now.list.length - 1, now.selected + (e.key === "ArrowDown" ? 1 : -1)))
      : moveInGrid(now.selected, e.key as GridKey, now.list.length, now.page);
    setState(s => ({
      ...s,
      selectedId: now.list[to]?.id,
      page: now.isTyped ? 0 : to < 0 ? now.page : Math.floor(to / PER_PAGE),
      held: now.apps,
    }));
  };

  return (
    <Layout role="none">
      {/* A press in the panel leaves the field its focus, which it loses only with the keyboard. */}
      <Plate isWindowMaterial isFloatingPanel role="dialog" aria-label={t`Launcher`} takesPointer testID={testID}>
        <LauncherField
          text={text}
          keys={isTyped ? LIST_KEYS : ALL_KEYS}
          activeID={list[selected] && `${testID}-${list[selected].id}`}
          testID={`${testID}-field`}
          onChangeText={typed => setState({ ...START, text: typed })}
          onKey={onKey}
        />
        <Divider role="none" />
        {!isTyped ? (
          <Pages role="none" $noticed={failed !== undefined}>
            {failed ? <Notice role="status" testID={`${testID}-notice`}><Tr>{failed.name} could not be opened.</Tr></Notice> : null}
            <AppGrid
              apps={list.slice(page * PER_PAGE, (page + 1) * PER_PAGE)}
              selected={selected - page * PER_PAGE}
              testID={testID}
              onOpen={open}
            />
            <PageDots
              page={page}
              count={pageCount(list.length)}
              testID={`${testID}-page`}
              onPage={to => setState(s => ({ ...s, page: to, selectedId: undefined }))}
            />
          </Pages>
        ) : list.length > 0 ? (
          <AppResults apps={list} selected={selected} testID={testID} onOpen={open} />
        ) : (
          <Empty role="none">
            {installed ? <EmptyText role="status" testID={`${testID}-none`}><Tr>No Results</Tr></EmptyText> : null}
          </Empty>
        )}
      </Plate>
    </Layout>
  );
};
