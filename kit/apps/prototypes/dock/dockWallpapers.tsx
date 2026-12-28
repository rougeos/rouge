// The dock's apps over every wallpaper at once (T780): whether each icon stands out from the material
// it is on, which takes the wallpaper's color.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";
import { WALLPAPER_CHOICES } from "../materials/tint-switches.ts";
import { WallpaperField } from "../materials/wallpaperField.tsx";
import { STRENGTH, WALLPAPERS, chromeStyle, windowSample } from "../materials/wallpaper-tint.ts";
import { APPS, KEPT } from "./dock-apps.ts";
import { METRICS } from "./dock-geometry.ts";
import { DockPicture } from "./dockPicture.tsx";

//
// Constants.
//

const M = METRICS.regular;
const BAR_W = KEPT.length * (M.tile + M.gap) + M.gap, BAR_H = M.tile + 2 * M.inset;
/** The wallpaper's room around the dock. */
const ROOM = 16;
const W = BAR_W + 2 * ROOM, H = BAR_H + 2 * ROOM;

/** The entry's size, with its padding. */
export const WALLPAPERS_SIZE: [number, number] = [2 * W + 24 + 48, 3 * (H + 20 + 24) + 24];

//
// Style.
//

const Page = tiwi(Row)`
  flex-wrap
  gap-6
`;

const Cell = tiwi(Column)`
  gap-1
`;

const Name = tiwi.text`
  text-xs
  text-secondary
`;

const Field = tiwi.view`
  relative
  overflow-hidden
  rounded-xl
  corner-continuous
`;

const Bar = tiwi.view`
  corner-continuous
  border-hairline
  border-line-1
  dark:border-line-2
  shadow-menu
`;

//
// Component.
//

export const DockWallpapers: FC = () => (
  <Page style={{ w: 2 * W + 24 }}>
    {WALLPAPER_CHOICES.map(({ value, label }) => {
      const sample = windowSample(WALLPAPERS[value], [W, H], "whole", [0, 0, W, H]);
      return (
        <Cell key={value}>
          <Name>{label}</Name>
          <Field style={{ w: W, h: H }}>
            <WallpaperField wallpaper={WALLPAPERS[value]} w={W} h={H} />
            <Bar role="none" style={{ abs: [ROOM, ROOM], w: BAR_W, h: BAR_H, radius: M.radius, ...chromeStyle("material", sample, STRENGTH.strong) }}>
              {KEPT.map((id, i) => (
                <view key={id} role="none" style={{ abs: [M.inset + i * (M.tile + M.gap), M.inset], w: M.tile, h: M.tile }}><DockPicture path={APPS[id].icon} tile={M.tile} /></view>
              ))}
            </Bar>
          </Field>
        </Cell>
      );
    })}
  </Page>
);
