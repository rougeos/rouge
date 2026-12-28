// A piece of the dock over one wallpaper, holding the pictures it is given (T2310).
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { METRICS } from "../dock/dock-geometry.ts";
import { DockPicture } from "../dock/dockPicture.tsx";
import { ACCENTS } from "../folder-icons/folder-choices.ts";
import type { FolderKind } from "../folder-icons/folder-drawing.ts";
import { FolderPicture } from "../folder-icons/folderPicture.tsx";
import { WallpaperField } from "../materials/wallpaperField.tsx";
import { STRENGTH, WALLPAPERS, chromeStyle, windowSample, type WallpaperId } from "../materials/wallpaper-tint.ts";

//
// Constants.
//

const M = METRICS.regular;
const STEP = M.tile + M.gap;
/** The wallpaper's room around the dock. */
const ROOM = 10;

//
// Props.
//

interface DockStripProps {
  readonly wallpaper: WallpaperId;
  /** The apps' pictures, in their order. */
  readonly apps: readonly string[];
  /** The folders after the separator; none, and there is no separator. */
  readonly folders: readonly FolderKind[];
}

//
// Style.
//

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

const Separator = tiwi.view`
  absolute
  bg-line-2
`;

//
// Component.
//

export const DockStrip: FC<DockStripProps> = props => {
  const { wallpaper, apps, folders } = props;
  const line = M.inset + apps.length * STEP;
  const barWidth = 2 * M.inset + (apps.length + folders.length) * STEP - (folders.length ? -1 : M.gap);
  const barHeight = M.tile + 2 * M.inset;
  const width = barWidth + 2 * ROOM, height = barHeight + 2 * ROOM;
  const sample = windowSample(WALLPAPERS[wallpaper], [width, height], "whole", [0, 0, width, height]);

  return (
    <Field style={{ w: width, h: height }}>
      <WallpaperField wallpaper={WALLPAPERS[wallpaper]} w={width} h={height} />
      <Bar role="none" style={{ abs: [ROOM, ROOM], w: barWidth, h: barHeight, radius: M.radius, ...chromeStyle("material", sample, STRENGTH.strong) }}>
        {apps.map((path, i) => (
          <view key={path} role="none" style={{ abs: [M.inset + i * STEP, M.inset], w: M.tile, h: M.tile }}><DockPicture path={path} tile={M.tile} /></view>
        ))}
        {folders.length ? <Separator role="none" style={{ abs: [line, M.inset + 4], w: 1, h: M.tile - 8 }} /> : null}
        {folders.map((kind, i) => (
          <view key={kind} role="none" style={{ abs: [line + 1 + M.gap + i * STEP, M.inset], w: M.tile, h: M.tile }}><FolderPicture kind={kind} mark="pressed" accent={ACCENTS.yellow.l} size={M.tile} /></view>
        ))}
      </Bar>
    </Field>
  );
};
