// The whole screen the overview is judged on (T801): the desktop with its windows, and over it the
// overview in one of its layouts (overviewLayout.ts). The menu bar and the dock stay.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";
import { APPS } from "../dock/dock-apps.ts";
import { AREA_H, BAR_H, SCREEN_H, SCREEN_W } from "../dock/dock-geometry.ts";
import { WallpaperField } from "../materials/wallpaperField.tsx";
import { STRENGTH, WALLPAPERS, chromeStyle, windowSample } from "../materials/wallpaper-tint.ts";
import { OverviewDesktop } from "./overviewDesktop.tsx";
import { OverviewDock } from "./overviewDock.tsx";
import { OverviewGroup } from "./overviewGroup.tsx";
import { OverviewTitle } from "./overviewTitle.tsx";
import { OverviewWindow } from "./overviewWindow.tsx";
import type { Overview } from "./useOverview.ts";

//
// Constants.
//

const WALLPAPER = WALLPAPERS.cold;
const MATERIAL = chromeStyle("material", windowSample(WALLPAPER, [SCREEN_W, SCREEN_H], "whole", [0, 0, SCREEN_W, SCREEN_H]), STRENGTH.strong);

//
// Props.
//

interface OverviewScreenProps {
  readonly overview: Overview;
  /** The share of its size the screen is drawn at. */
  readonly scale: number;
  /** A picture to look at: nothing on it takes a press. */
  readonly isStill?: boolean;
}

//
// Style.
//

// The room that the screen takes at its share; the screen is laid out at full size and drawn smaller.
const Room = tiwi.view`
  relative
  shrink-0
  overflow-hidden
`;

const Screen = tiwi.view`
  absolute
  overflow-hidden
  bg-black
`;

const Area = tiwi.view`
  absolute
  overflow-hidden
  corner-continuous
`;

const MenuBar = tiwi.view`
  absolute
`;

const MenuTitle = tiwi.text`
  absolute
  text-xs
  font-semibold
  text-white/90
`;

const Sheet = tiwi.view`
  absolute
  inset-0
  exit-standard
  ${{
    entering: "enter-standard",
  }}
`;

const Backdrop = tiwi.view`
  absolute
  inset-0
`;

// Where a window was before the last change moved it.
const Outline = tiwi.view`
  absolute
  rounded-lg
  corner-continuous
  border-2
  border-dashed
  border-accent
`;

//
// Component.
//

export const OverviewScreen: FC<OverviewScreenProps> = props => {
  const { overview, scale, isStill } = props;
  const { layout, isOpen, world, at, change } = overview;
  const here = world.windows.filter(w => w.desktop === world.desktop);
  const active = world.order.filter(id => here.some(w => w.id === id)).at(-1);
  const shown = isOpen ? world.windows.filter(w => w.id in at.pictures) : here;
  // From back to front, so that a window on its way passes the others as it lies.
  const drawn = [...shown].sort((a, b) => world.order.indexOf(a.id) - world.order.indexOf(b.id));
  const front = world.windows.find(w => w.id === active);
  const desktops = Array.from({ length: world.desktops }, (_, i) => i);

  return (
    <Room role="none" style={{ w: SCREEN_W * scale, h: SCREEN_H * scale }}>
      <Screen role="group" aria-label={t`Screen`} testID="viewport-overview-screen" style={{ abs: [0, 0], w: SCREEN_W, h: SCREEN_H, scale, transformOrigin: "top left" }}>
        <MenuBar role="group" aria-label={t`Menu Bar`} style={{ abs: [0, 0], w: SCREEN_W, h: BAR_H }}>
          <MenuTitle style={{ abs: [16, 6] }}>{APPS[front?.app ?? "files"].name}</MenuTitle>
        </MenuBar>
        <Area role="none" style={{ abs: [0, BAR_H], w: SCREEN_W, h: AREA_H, radius: 16 }}>
          <WallpaperField wallpaper={WALLPAPER} w={SCREEN_W} h={AREA_H} />
        </Area>
        {isOpen ? (
          <Sheet role="none" $entering={overview.isOpenedByHand}>
            <Area role="none" style={{ abs: [0, BAR_H], w: SCREEN_W, h: AREA_H, radius: 16, ...MATERIAL }}>
              <Backdrop role="none" testID="overview-backdrop" onPress={isStill ? undefined : () => overview.onOpenChange(false)} />
            </Area>
            {(layout === "columns" ? at.rows : at.strip).map((rect, i) => (
              <OverviewDesktop key={desktops[i]} index={i} rect={rect} form={layout === "columns" ? "row" : "picture"} windows={world.windows.filter(w => w.desktop === i)} isCurrent={world.desktop === i} onPress={isStill ? undefined : () => overview.onDesktop(i)} />
            ))}
            {at.groups.map(group => <OverviewGroup key={group.app} app={group.app} rect={group.rect} form={layout === "columns" ? "foot" : "plate"} />)}
            {(change?.outlines ?? []).map((rect, i) => <Outline key={i} role="none" style={{ abs: [rect[0], rect[1]], w: rect[2], h: rect[3] }} />)}
          </Sheet>
        ) : null}
        {drawn.map(w => (
          <OverviewWindow
            key={w.id}
            window={w}
            picture={isOpen ? at.pictures[w.id] : undefined}
            isActive={w.id === active}
            isNew={overview.openedByHand.includes(w.id)}
            onPress={isStill ? undefined : () => overview.onGoTo(w.id)}
            onClose={() => overview.onClose(w.id)}
          />
        ))}
        {isOpen ? drawn.map(w => <OverviewTitle key={w.id} window={w} rect={at.titles[w.id]!} hasIcon={layout === "anew"} isNew={overview.hasChanged} />) : null}
        <OverviewDock material={MATERIAL} onOpenWindow={isStill ? () => {} : overview.onOpenWindow} />
      </Screen>
    </Room>
  );
};
