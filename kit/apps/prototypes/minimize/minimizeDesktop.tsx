// The desktop of the minimize round (T1941): the dock's own screen (T780), with three windows and their
// pictures. A window that leaves or comes back is a picture that passes over the dock; the live window
// waits out of sight, and the picture in the dock takes over where the moving one ends.
import { useState, type FC, type ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";
import { Row, WindowChromeContext } from "@rouge-kit/components";
import { APPS, FOLDERS, type AppId } from "../dock/dock-apps.ts";
import { FIRST_CHOICES } from "../dock/dock-choices.ts";
import { AREA_H, BAR_H, METRICS, SCREEN_H, SCREEN_W, SEPARATOR, dockPlace, layoutDock, reservedHeight } from "../dock/dock-geometry.ts";
import { Dock } from "../dock/dock.tsx";
import { MiniaturesContext, type Miniature } from "../dock/miniatures-context.ts";
import type { DockDesktopState, DockWindow } from "../dock/useDockDesktop.ts";
import { STRENGTH, WALLPAPERS, chromeStyle, windowSample } from "../materials/wallpaper-tint.ts";
import { WallpaperField } from "../materials/wallpaperField.tsx";
import { LiveWindow } from "./liveWindow.tsx";
import { MovingWindow } from "./movingWindow.tsx";
import { PulledWindow } from "./pulledWindow.tsx";
import { useFlights } from "./useFlights.ts";
import { MARGIN, type WindowPicture } from "./window-pictures.tsx";
import { WindowInside } from "./windowInside.tsx";
import { PULL, SLOWER, SPRINGS, lasts, type Rect, type Speed, type Way } from "./ways.ts";

//
// Constants.
//

const METRIC = METRICS.regular;
/** The rounded area under the black bar (screen-corners.ts, `r16`). */
const AREA_RADIUS = 16;
const ZOOMED: Rect = { x: 0, y: 0, w: SCREEN_W, h: AREA_H - reservedHeight(METRIC) };

const WALLPAPER = WALLPAPERS[FIRST_CHOICES.wallpaper];
const CHROME = chromeStyle("material", windowSample(WALLPAPER, [SCREEN_W, SCREEN_H], "whole", [0, 0, SCREEN_W, SCREEN_H]), STRENGTH.strong);

//
// Props.
//

interface MinimizeDesktopProps {
  readonly way: Way;
  readonly speed: Speed;
  readonly state: DockDesktopState;
  /** Pictures only: every window held at this share of its way. */
  readonly heldAt: number | undefined;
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
`;

//
// Component.
//

const placeOf = (w: DockWindow): Rect => (w.isZoomed ? ZOOMED : { x: w.at[0], y: w.at[1], w: w.size[0], h: w.size[1] });

export const MinimizeDesktop: FC<MinimizeDesktopProps> = props => {
  const { way, speed, state, heldAt } = props;
  const { desktop } = state;
  const { windows } = desktop;
  const [pictures, setPictures] = useState<Readonly<Record<string, WindowPicture>>>({});
  const flights = useFlights(windows, isAway => lasts(way, isAway, speed));

  // The dock's items, in order (dockDesktop.tsx).
  const running = (Object.keys(APPS) as AppId[]).filter(a => !desktop.kept.includes(a) && state.stateOf(a) !== "closed");
  const away = windows.filter(w => w.isMinimized).map(w => `window-${w.id}`).sort();
  const ids = ["apps", `${SEPARATOR}-start`, ...desktop.kept, ...running, `${SEPARATOR}-end`, ...FOLDERS.map(f => `folder-${f.id}`), ...away];
  const layout = layoutDock(ids, METRIC);
  const [dockX, dockY] = dockPlace(layout, METRIC);

  // Where a window is in the dock. One that has left it goes on from where it was: the dock has closed
  // its place already.
  const [slots, setSlots] = useState<Readonly<Record<string, Rect>>>({});
  const slotOf = (w: DockWindow): Rect => {
    const start = layout.starts[`window-${w.id}`];
    const place = placeOf(w), h = (METRIC.tile * place.h) / place.w;
    return start == null
      ? slots[w.id] ?? { x: dockX + layout.width, y: dockY + METRIC.inset, w: METRIC.tile, h }
      : { x: dockX + start, y: dockY + METRIC.inset + (METRIC.tile - h) / 2, w: METRIC.tile, h };
  };
  const slotsNow = Object.fromEntries(windows.map(w => [w.id, slotOf(w)]));
  if (JSON.stringify(slotsNow) !== JSON.stringify(slots)) {
    setSlots(slotsNow);
  }

  const miniatures = Object.fromEntries(windows.flatMap((w): [string, Miniature][] => {
    const picture = pictures[w.id];
    const isFlying = flights[w.id]?.isFlying ?? false;
    return picture ? [[w.id, { ...picture.small, margin: MARGIN / placeOf(w).w, isHere: way === "inPlace" || !isFlying, isAppearing: way === "inPlace" }]] : [];
  }));

  /** What a window has behind it: the wallpaper, and the windows under it. */
  const behindOf = (index: number): { key: string; tree: ReactNode } => {
    const under = windows.slice(0, index).filter(w => !w.isMinimized);
    return {
      key: under.map(w => `${w.id} ${Object.values(placeOf(w)).join(" ")}`).join(", "),
      tree: (
        <>
          <WallpaperField wallpaper={WALLPAPER} w={SCREEN_W} h={AREA_H} />
          {under.map(w => {
            const { x, y, w: width, h: height } = placeOf(w);
            return (
              <view key={w.id} role="none" style={{ abs: [x, y], w: width, h: height }}>
                <WindowChromeContext.Provider value={{ material: { fill: CHROME.fill } }}>
                  <WindowInside window={w} width={width} height={height} isActive={false} testID={`behind-${w.id}`} onMinimize={() => {}} onZoom={() => {}} />
                </WindowChromeContext.Provider>
              </view>
            );
          })}
        </>
      ),
    };
  };

  const drawMoving = (w: DockWindow) => {
    const picture = pictures[w.id], flight = flights[w.id];
    if (!picture || !flight) {
      return undefined;
    }
    const place = placeOf(w), slot = slotsNow[w.id]!;
    if (way === "pulled") {
      const seconds = (flight.isAway ? PULL.away : PULL.back) * SLOWER[speed];
      return <PulledWindow key={w.id} picture={picture} place={place} slot={slot} seconds={seconds} isAway={flight.isAway} isFlying={flight.isFlying} heldAt={heldAt} />;
    }
    const { across, down } = SPRINGS[way][flight.isAway ? "away" : "back"];
    const springs = { across: across * SLOWER[speed], down: down * SLOWER[speed] };
    return (
      <MovingWindow
        key={w.id}
        picture={picture}
        size={[place.w, place.h]}
        place={flight.isAway && way !== "inPlace" ? slot : place}
        springs={flight.isFlying ? springs : undefined}
        hasFilm={w.app === "videos"}
        isShown={flight.isFlying}
        isFaded={flight.isAway && way === "inPlace"}
        testID={`minimize-moving-${w.id}`}
      />
    );
  };

  const frontApp = windows.find(w => w.id === desktop.front)?.app ?? "files";
  return (
    <Screen style={{ w: SCREEN_W, h: SCREEN_H }}>
      <MenuBar role="none" style={{ abs: [0, 0], w: SCREEN_W, h: BAR_H }}>
        <AppName>{APPS[frontApp].name}</AppName>
        {[t`File`, t`Edit`, t`View`, t`Window`, t`Help`].map((title, i) => <MenuTitle key={i}>{title}</MenuTitle>)}
      </MenuBar>
      <Area role="none" style={{ abs: [0, BAR_H], w: SCREEN_W, h: AREA_H, radius: AREA_RADIUS }}>
        <WallpaperField wallpaper={WALLPAPER} w={SCREEN_W} h={AREA_H} />
        <Background role="none" onPress={() => state.onFocusWindow(undefined)} />
        {windows.map((w, i) => {
          const behind = behindOf(i);
          return (
            <LiveWindow
              key={w.id}
              window={w}
              place={placeOf(w)}
              chrome={CHROME}
              isActive={desktop.front === w.id}
              isHidden={w.isMinimized || (flights[w.id]?.isFlying ?? false)}
              picture={pictures[w.id]}
              behind={behind.tree}
              behindKey={behind.key}
              onPicture={picture => setPictures(all => ({ ...all, [w.id]: picture }))}
              onFocus={() => state.onFocusWindow(w.id)}
              onMove={at => state.onMove(w.id, at)}
              onMinimize={() => state.onMinimize(w.id)}
              onZoom={() => state.onZoom(w.id)}
            />
          );
        })}
        <MiniaturesContext.Provider value={miniatures}>
          <DockLayer role="none" style={{ abs: [dockX, dockY], w: layout.width, h: layout.height + METRIC.edge }}>
            <Dock ids={ids} metrics={METRIC} choices={FIRST_CHOICES} material={CHROME} state={state} onChange={() => {}} onBusy={() => {}} />
          </DockLayer>
        </MiniaturesContext.Provider>
        {windows.map(drawMoving)}
      </Area>
    </Screen>
  );
};
