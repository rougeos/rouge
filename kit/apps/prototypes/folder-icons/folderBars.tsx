// The download's bar on the folder (T1907): a line for each look, with today's first, at four points of
// a download, at both sizes of the dock and large.
import type { FC } from "react";
import { t, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";
import { METRICS } from "../dock/dock-geometry.ts";
import type { DockSize } from "../dock/dock-choices.ts";
import { WallpaperField } from "../materials/wallpaperField.tsx";
import { STRENGTH, WALLPAPERS, chromeStyle, windowSample, type WallpaperId } from "../materials/wallpaper-tint.ts";
import { folderPicture, type Look } from "./folder-choices.ts";
import { FolderProgress, type BarLook } from "./folderProgress.tsx";

//
// Constants.
//

const BARS: readonly { readonly bar: BarLook; readonly name: Text }[] = [
  { bar: "today", name: t`Today` },
  { bar: "front", name: t`1 On the front` },
  { bar: "light", name: t`2 On the front, light` },
  { bar: "foot", name: t`3 Along the foot` },
];
const SHARES = [0.05, 0.35, 0.62, 0.95] as const;
/** The wallpaper's room around the dock. */
const ROOM = 10;
const LARGE = 96;

//
// Props.
//

interface FolderBarsProps {
  readonly look: Look;
}

interface BarDockProps extends FolderBarsProps {
  readonly bar: BarLook;
  readonly wallpaper: WallpaperId;
  readonly size: DockSize;
}

//
// Style.
//

const Table = tiwi(Column)`
  gap-5
`;

const Group = tiwi(Column)`
  gap-2
`;

const Line = tiwi(Row)`
  items-center
  gap-4
`;

const Name = tiwi.text`
  text-sm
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

const BarDock: FC<BarDockProps> = props => {
  const { look, bar, wallpaper, size } = props;
  const { tile, gap, inset, radius } = METRICS[size];
  const w = 2 * inset + SHARES.length * (tile + gap) - gap, h = tile + 2 * inset;
  const field = [w + 2 * ROOM, h + 2 * ROOM] as const;
  const sample = windowSample(WALLPAPERS[wallpaper], field, "whole", [0, 0, ...field]);
  return (
    <Field style={{ w: field[0], h: field[1] }}>
      <WallpaperField wallpaper={WALLPAPERS[wallpaper]} w={field[0]} h={field[1]} />
      <Bar role="none" style={{ abs: [ROOM, ROOM], w, h, radius, ...chromeStyle("material", sample, STRENGTH.strong) }}>
        {SHARES.map((share, i) => (
          <view key={share} role="none" style={{ abs: [inset + i * (tile + gap), inset], w: tile, h: tile }}>
            <FolderProgress picture={folderPicture(look, "downloads")} bar={bar} share={share} tile={tile} />
          </view>
        ))}
      </Bar>
    </Field>
  );
};

export const FolderBars: FC<FolderBarsProps> = props => {
  const { look } = props;
  return (
    <Table>
      {BARS.map(({ bar, name }) => (
        <Group key={bar}>
          <Name>{name}</Name>
          <Line>
            <BarDock look={look} bar={bar} wallpaper="cold" size="regular" />
            <BarDock look={look} bar={bar} wallpaper="warm" size="regular" />
            <BarDock look={look} bar={bar} wallpaper="night" size="small" />
            {[0.35, 0.62].map(share => (
              <view key={share} role="none" style={{ w: LARGE, h: LARGE }}>
                <FolderProgress picture={folderPicture(look, "downloads")} bar={bar} share={share} tile={LARGE} />
              </view>
            ))}
          </Line>
        </Group>
      ))}
    </Table>
  );
};
