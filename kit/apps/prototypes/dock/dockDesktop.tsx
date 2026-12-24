// The desktop the dock is judged on (T780): a whole screen, 1440 by 900, with the black menu bar, a
// wallpaper of T612's, the windows tinted by it, and the dock (dock.tsx). It takes the choices
// being compared and does them: a dock that hides goes under the screen's edge and comes back when
// the pointer reaches the edge; a zoomed window ends above a dock that is always there and goes to
// the screen's edge when it hides.
import { useEffect, useRef, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";
import { Row } from "@rouge-kit/components";
import { WallpaperField } from "../materials/wallpaperField.tsx";
import { STRENGTH, WALLPAPERS, chromeStyle, windowSample } from "../materials/wallpaper-tint.ts";
import { Dock } from "./dock.tsx";
import { APPS, FOLDERS, type AppId } from "./dock-apps.ts";
import type { DockChoices, FolderLayout } from "./dock-choices.ts";
import { AREA_H, BAR_H, METRICS, SCREEN_H, SCREEN_W, SEPARATOR, dockPlace, layoutDock, reservedHeight } from "./dock-geometry.ts";
import { DockWindow } from "./dockWindow.tsx";
import type { DockDesktopState } from "./useDockDesktop.ts";

//
// Constants.
//

/** How long a hidden dock stays after the pointer has left it, so that a pointer that slips off its
 *  edge does not lose it. */
const LEAVE_MS = 300;
/** The strip along the screen's edge that calls a hidden dock. */
const EDGE = 3;
/** The rounded area under the black bar (screen-corners.ts, `r16`). */
const AREA_RADIUS = 16;

//
// Props.
//

interface DockDesktopProps {
  readonly choices: DockChoices;
  readonly state: DockDesktopState;
  /** Previews only (dock.tsx), and a hidden dock called. */
  readonly initialFolder?: string;
  readonly initialMenu?: string;
  readonly shownName?: string;
  readonly isInitiallyCalled?: boolean;
  readonly onFolderLayout: (layout: FolderLayout) => void;
}

//
// Style.
//

const Screen = tiwi.view`
  relative
  overflow-hidden
  bg-black
`;

const MenuBar = tiwi(Row)`
  absolute
  items-center
  gap-4
  px-4
`;

const AppName = tiwi.text`
  text-[13px]
  font-semibold
  text-white/90
`;

const MenuTitle = tiwi.text`
  text-[13px]
  text-white/90
`;

const Spring = tiwi.view`
  grow
`;

const Clock = tiwi.text`
  text-[13px]
  text-white/90
  tabular-nums
`;

const Area = tiwi.view`
  absolute
  overflow-hidden
  corner-continuous
`;

const Background = tiwi.view`
  absolute
  inset-0
`;

const DockLayer = tiwi.view`
  absolute

  ${{
    way: {
      in: "motion-move",
      out: "motion-move-out",
    },
  }}
`;

const HotEdge = tiwi.view`
  absolute
`;

//
// Component.
//

export const DockDesktop: FC<DockDesktopProps> = props => {
  const { choices, state, initialFolder, initialMenu, shownName, isInitiallyCalled, onFolderLayout } = props;
  const { desktop } = state;
  const [isCalled, setIsCalled] = useState(isInitiallyCalled ?? false);
  const [isBusy, setIsBusy] = useState(initialFolder != null || initialMenu != null);
  const leaving = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  useEffect(() => () => clearTimeout(leaving.current), []);

  const m = METRICS[choices.size];
  const hides = choices.presence === "hides";
  const isDockShown = !hides || isCalled || isBusy;

  // The dock's items, in order. An app that is not kept is there while it runs.
  const running = (Object.keys(APPS) as AppId[]).filter(a => !desktop.kept.includes(a) && state.stateOf(a) !== "closed");
  const away = choices.minimized === "beside" ? desktop.windows.filter(w => w.isMinimized).map(w => `window-${w.id}`).sort() : [];
  const ids = ["apps", `${SEPARATOR}-start`, ...desktop.kept, ...running, `${SEPARATOR}-end`, ...FOLDERS.map(f => `folder-${f.id}`), ...away];
  const layout = layoutDock(ids, m);
  const [dockX, dockY] = dockPlace(layout, m);

  const wallpaper = WALLPAPERS[choices.wallpaper];
  const sample = windowSample(wallpaper, [SCREEN_W, SCREEN_H], "whole", [0, 0, SCREEN_W, SCREEN_H]);
  const chrome = chromeStyle("material", sample, STRENGTH.strong);
  const material = choices.tint === "tinted" ? chrome : chromeStyle("material", undefined, 0);

  const zoomed = [0, 0, SCREEN_W, AREA_H - (hides ? 0 : reservedHeight(m))] as const;
  const frontApp = desktop.windows.find(w => w.id === desktop.front)?.app ?? "files";

  const pointer = (isOver: boolean) => {
    clearTimeout(leaving.current);
    if (isOver) {
      setIsCalled(true);
    } else {
      leaving.current = setTimeout(() => setIsCalled(false), LEAVE_MS);
    }
  };

  return (
    <Screen style={{ w: SCREEN_W, h: SCREEN_H }}>
      <MenuBar role="none" style={{ abs: [0, 0], w: SCREEN_W, h: BAR_H }}>
        <AppName>{APPS[frontApp].name}</AppName>
        {[t`File`, t`Edit`, t`View`, t`Window`, t`Help`].map((title, i) => <MenuTitle key={i}>{title}</MenuTitle>)}
        <Spring role="none" />
        <Clock>{t`Wed Dec 23  9:41`}</Clock>
      </MenuBar>
      <Area role="none" style={{ abs: [0, BAR_H], w: SCREEN_W, h: AREA_H, radius: AREA_RADIUS }}>
        <WallpaperField wallpaper={wallpaper} w={SCREEN_W} h={AREA_H} />
        <Background role="none" testID="dock-desktop-background" onPress={() => state.onFocusWindow(undefined)} />
        {desktop.windows.map(w => {
          const slotId = choices.minimized === "beside" ? `window-${w.id}` : w.app;
          return (
            <DockWindow
              key={w.id}
              window={w}
              rect={w.isZoomed ? zoomed : [w.at[0], w.at[1], w.size[0], w.size[1]]}
              slot={[dockX + (layout.starts[slotId] ?? layout.width / 2), dockY + m.inset, m.tile]}
              chrome={chrome}
              isActive={desktop.front === w.id}
              onFocus={() => state.onFocusWindow(w.id)}
              onMove={at => state.onMove(w.id, at)}
              onMinimize={() => state.onMinimize(w.id)}
              onZoom={() => state.onZoom(w.id)}
              onClose={() => state.onClose(w.id)}
            />
          );
        })}
        {hides ? <HotEdge role="none" testID="dock-edge" style={{ abs: [dockX, AREA_H - EDGE], w: layout.width, h: EDGE }} onHoverChange={isOver => { if (isOver) { pointer(true); } }} /> : null}
        {/* As wide as the dock and down to the edge, so that the way from the edge to an icon is inside it. */}
        <DockLayer
          role="none"
          $way={isDockShown ? "in" : "out"}
          style={{ abs: [dockX, dockY], w: layout.width, h: layout.height + m.edge, off: [0, isDockShown ? 0 : layout.height + m.edge + 12] }}
          onHoverChange={hides ? pointer : undefined}
        >
          <Dock ids={ids} metrics={m} choices={choices} material={material} state={state} initialFolder={initialFolder} initialMenu={initialMenu} shownName={shownName} onFolderLayout={onFolderLayout} onBusy={setIsBusy} />
        </DockLayer>
      </Area>
    </Screen>
  );
};
