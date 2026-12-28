// One dock with app icons and the four folders, over one wallpaper (T1907).
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { APPS, type AppId } from "../dock/dock-apps.ts";
import { METRICS } from "../dock/dock-geometry.ts";
import { DockPicture } from "../dock/dockPicture.tsx";
import { WallpaperField } from "../materials/wallpaperField.tsx";
import { STRENGTH, WALLPAPERS, chromeStyle, windowSample, type WallpaperId } from "../materials/wallpaper-tint.ts";
import { KINDS } from "./folder-choices.ts";
import type { MarkLook } from "./folder-drawing.ts";
import { FolderPicture } from "./folderPicture.tsx";

//
// Constants.
//

/** Mail's orange is the app icon nearest to the yellow; Files' tile is next to the folders. */
const NEIGHBORS: readonly AppId[] = ["mail", "messages", "music", "files"];

const M = METRICS.regular;
const STEP = M.tile + M.gap;
const BAR_W = 2 * M.inset + (NEIGHBORS.length + KINDS.length) * STEP + 1;
const BAR_H = M.tile + 2 * M.inset;
/** The separator's place, between the apps and the folders. */
const LINE = M.inset + NEIGHBORS.length * STEP;
/** The wallpaper's room around the dock. */
const ROOM = 12;
const FIELD_W = BAR_W + 2 * ROOM, FIELD_H = BAR_H + 2 * ROOM;

//
// Props.
//

interface FolderDockProps {
  readonly mark: MarkLook;
  readonly accent: string;
  readonly wallpaper: WallpaperId;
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

export const FolderDock: FC<FolderDockProps> = props => {
  const { mark, accent, wallpaper } = props;
  const sample = windowSample(WALLPAPERS[wallpaper], [FIELD_W, FIELD_H], "whole", [0, 0, FIELD_W, FIELD_H]);
  return (
    <Field style={{ w: FIELD_W, h: FIELD_H }}>
      <WallpaperField wallpaper={WALLPAPERS[wallpaper]} w={FIELD_W} h={FIELD_H} />
      <Bar role="none" style={{ abs: [ROOM, ROOM], w: BAR_W, h: BAR_H, radius: M.radius, ...chromeStyle("material", sample, STRENGTH.strong) }}>
        {NEIGHBORS.map((id, i) => (
          <view key={id} role="none" style={{ abs: [M.inset + i * STEP, M.inset], w: M.tile, h: M.tile }}><DockPicture path={APPS[id].icon} tile={M.tile} /></view>
        ))}
        <Separator role="none" style={{ abs: [LINE, M.inset + 4], w: 1, h: M.tile - 8 }} />
        {KINDS.map((kind, i) => (
          <view key={kind} role="none" style={{ abs: [LINE + 1 + M.gap + i * STEP, M.inset], w: M.tile, h: M.tile }}><FolderPicture kind={kind} mark={mark} accent={accent} size={M.tile} /></view>
        ))}
      </Bar>
    </Field>
  );
};
