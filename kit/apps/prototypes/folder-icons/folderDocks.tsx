// The four folders at the end of the dock, over every wallpaper (T1907):
// whether each stands out from the material, and from the app icons before it.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Row } from "@rouge-kit/components";
import { APPS, type AppId } from "../dock/dock-apps.ts";
import { METRICS } from "../dock/dock-geometry.ts";
import { DockPicture } from "../dock/dockPicture.tsx";
import { WallpaperField } from "../materials/wallpaperField.tsx";
import { STRENGTH, WALLPAPERS, WALLPAPER_IDS, chromeStyle, windowSample, type WallpaperId } from "../materials/wallpaper-tint.ts";
import { KINDS, folderPicture, type Look } from "./folder-choices.ts";

//
// Constants.
//

/** Files' blue tile is next to the folders, the hardest neighbor. */
const NEIGHBORS: readonly AppId[] = ["messages", "music", "settings", "files"];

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

interface FolderDocksProps {
  readonly look: Look;
}

interface FolderDockProps {
  readonly look: Look;
  readonly wallpaper: WallpaperId;
}

//
// Style.
//

const Docks = tiwi(Row)`
  flex-wrap
  gap-4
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

const Separator = tiwi.view`
  absolute
  bg-line-2
`;

//
// Component.
//

const FolderDock: FC<FolderDockProps> = props => {
  const { look, wallpaper } = props;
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
          <view key={kind} role="none" style={{ abs: [LINE + 1 + M.gap + i * STEP, M.inset], w: M.tile, h: M.tile }}><DockPicture path={folderPicture(look, kind)} tile={M.tile} /></view>
        ))}
      </Bar>
    </Field>
  );
};

export const FolderDocks: FC<FolderDocksProps> = props => {
  const { look } = props;
  return (
    <Docks>
      {WALLPAPER_IDS.map(id => <FolderDock key={id} look={look} wallpaper={id} />)}
    </Docks>
  );
};
