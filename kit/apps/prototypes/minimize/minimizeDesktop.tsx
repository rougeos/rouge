// The desktop of the minimize round (T1941): the dock's own screen (T780), with three windows. All of it but
// the dock is drawn from pictures made once (useWindowLooks.tsx). A window that leaves or comes back passes
// over the dock, and its picture in the dock takes over where the moving one ends.
import { useState, type FC } from "react";
import { Image } from "@rouge-kit/react";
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
import { MovingWindow } from "./movingWindow.tsx";
import { StandingWindow } from "./standingWindow.tsx";
import { useFlights } from "./useFlights.ts";
import { useWindowLooks } from "./useWindowLooks.tsx";
import { MARGIN } from "./window-looks.tsx";
import { WindowInside } from "./windowInside.tsx";
import { SLOWER, SPRINGS, bendOf, lasts, type Bend, type Rect, type Speed } from "./way.ts";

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
  readonly bend: Bend;
  readonly speed: Speed;
  readonly state: DockDesktopState;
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

const Wallpaper = tiwi(Image)`
  absolute
  inset-0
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

/** A window for its picture: its chrome with its color but no blur, as what shows through is apart. */
const drawInside = (window: DockWindow, { w, h }: Rect, isActive: boolean) => (
  <WindowChromeContext.Provider value={{ material: { fill: CHROME.fill } }}>
    <WindowInside window={window} width={w} height={h} isActive={isActive} />
  </WindowChromeContext.Provider>
);

export const MinimizeDesktop: FC<MinimizeDesktopProps> = props => {
  const { bend, speed, state } = props;
  const { desktop } = state;
  const { windows } = desktop;
  const { ground, looks } = useWindowLooks({ wallpaper: WALLPAPER, windows, placeOf, draw: drawInside });
  const flights = useFlights(windows, desktop.front, isAway => lasts(isAway, speed));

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
    const own = looks[w.id], flight = flights[w.id];
    return own && flight ? [[w.id, { ...(flight.isActive ? own.active : own.inactive).small, margin: MARGIN / placeOf(w).w, isHere: !flight.isFlying }]] : [];
  }));

  const drawStanding = (w: DockWindow) => {
    const own = looks[w.id], isActive = desktop.front === w.id;
    return ground && own && !w.isMinimized && !flights[w.id]?.isFlying ? (
      <StandingWindow
        key={w.id}
        window={w}
        look={isActive ? own.active : own.inactive}
        ground={ground}
        place={placeOf(w)}
        isActive={isActive}
        onFocus={() => state.onFocusWindow(w.id)}
        onMove={at => state.onMove(w.id, at)}
        onMinimize={() => state.onMinimize(w.id)}
        onZoom={() => state.onZoom(w.id)}
      />
    ) : undefined;
  };

  const drawMoving = (w: DockWindow) => {
    const own = looks[w.id], flight = flights[w.id];
    if (!ground || !own || !flight) {
      return undefined;
    }
    const place = placeOf(w), slot = slotsNow[w.id]!;
    const { lead, path } = SPRINGS[flight.isAway ? "away" : "back"];
    return (
      <MovingWindow
        key={w.id}
        look={flight.isActive ? own.active : own.inactive}
        ground={ground}
        place={place}
        slot={slot}
        bend={bendOf(bend, place, slot)}
        isAway={flight.isAway}
        springs={flight.isFlying ? { lead: lead * SLOWER[speed], path: path * SLOWER[speed] } : undefined}
        hasFilm={w.app === "videos"}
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
        {ground
          ? <Wallpaper source={{ pixels: ground.wallpaper }} fit="fill" isDecorative />
          : <WallpaperField wallpaper={WALLPAPER} w={SCREEN_W} h={AREA_H} />}
        <Background role="none" onPress={() => state.onFocusWindow(undefined)} />
        {windows.map(drawStanding)}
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
