// The download's bar on the folder (T1907): its two places, at five points of a download, at both sizes
// of the dock and large.
import type { FC } from "react";
import { t, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";
import { METRICS } from "../dock/dock-geometry.ts";
import type { DockSize } from "../dock/dock-choices.ts";
import { WallpaperField } from "../materials/wallpaperField.tsx";
import { STRENGTH, WALLPAPERS, chromeStyle, windowSample, type WallpaperId } from "../materials/wallpaper-tint.ts";
import type { MarkLook } from "./folder-drawing.ts";
import { FolderPicture } from "./folderPicture.tsx";
import { FolderProgress, type BarPlace } from "./folderProgress.tsx";

//
// Constants.
//

const PLACES: readonly { readonly place: BarPlace; readonly name: Text }[] = [
  { place: "under", name: t`Bar 1: under the arrow` },
  { place: "middle", name: t`Bar 2: in the arrow's place` },
];
const SHARES = [0.05, 0.35, 0.62, 0.95] as const;
/** The wallpaper's room around the dock. */
const ROOM = 10;
const LARGE = 96;

//
// Props.
//

interface FolderBarsProps {
  readonly mark: MarkLook;
  readonly accent: string;
}

interface BarDockProps extends FolderBarsProps {
  readonly place: BarPlace;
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

/** Downloads at rest, then with a download at each point. */
const BarDock: FC<BarDockProps> = props => {
  const { mark, accent, place, wallpaper, size } = props;
  const { tile, gap, inset, radius } = METRICS[size];
  const w = 2 * inset + (SHARES.length + 1) * (tile + gap) - gap, h = tile + 2 * inset;
  const field = [w + 2 * ROOM, h + 2 * ROOM] as const;
  const sample = windowSample(WALLPAPERS[wallpaper], field, "whole", [0, 0, ...field]);
  return (
    <Field style={{ w: field[0], h: field[1] }}>
      <WallpaperField wallpaper={WALLPAPERS[wallpaper]} w={field[0]} h={field[1]} />
      <Bar role="none" style={{ abs: [ROOM, ROOM], w, h, radius, ...chromeStyle("material", sample, STRENGTH.strong) }}>
        <view role="none" style={{ abs: [inset, inset], w: tile, h: tile }}><FolderPicture kind="downloads" mark={mark} accent={accent} size={tile} /></view>
        {SHARES.map((share, i) => (
          <view key={share} role="none" style={{ abs: [inset + (i + 1) * (tile + gap), inset], w: tile, h: tile }}>
            <FolderProgress mark={mark} accent={accent} place={place} share={share} tile={tile} />
          </view>
        ))}
      </Bar>
    </Field>
  );
};

export const FolderBars: FC<FolderBarsProps> = props => {
  const { mark, accent } = props;
  return (
    <Table>
      {PLACES.map(({ place, name }) => (
        <Group key={place}>
          <Name>{name}</Name>
          <Line>
            <BarDock mark={mark} accent={accent} place={place} wallpaper="cold" size="regular" />
            <BarDock mark={mark} accent={accent} place={place} wallpaper="bright" size="regular" />
            <BarDock mark={mark} accent={accent} place={place} wallpaper="night" size="small" />
            {[0.35, 0.62].map(share => (
              <view key={share} role="none" style={{ w: LARGE, h: LARGE }}>
                <FolderProgress mark={mark} accent={accent} place={place} share={share} tile={LARGE} />
              </view>
            ))}
          </Line>
        </Group>
      ))}
    </Table>
  );
};
