// A piece of desktop at its real size in one of T1604's materials: a window in front, one behind it, a
// menu, the dock, and small, a window without a blur.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";
import { WallpaperField } from "../materials/wallpaperField.tsx";
import { WALLPAPERS, type WallpaperId } from "../materials/wallpaper-tint.ts";
import { materialPaint, opaquePaint, type MaterialChoice } from "./material-choices.ts";
import { OpaqueWindow } from "./opaqueWindow.tsx";
import { RoundDock, dockSize } from "./roundDock.tsx";
import { RoundMenu } from "./roundMenu.tsx";
import { RoundWindow } from "./roundWindow.tsx";

//
// Constants.
//

export const PIECE_W = 708, PIECE_H = 446;

//
// Props.
//

interface MaterialPieceProps {
  readonly number: number;
  readonly choice: MaterialChoice;
  readonly wallpaper: WallpaperId;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-2
`;

const Caption = tiwi(Row)`
  items-baseline
  gap-2
`;

const Name = tiwi.text`
  text-xs
  font-semibold
  text-primary
`;

const Figures = tiwi.text`
  text-xs
  text-secondary
`;

const Ground = tiwi.view`
  relative
  overflow-hidden
  rounded-xl
  corner-continuous
`;

//
// Component.
//

export const MaterialPiece: FC<MaterialPieceProps> = props => {
  const { number, choice, wallpaper } = props;
  const paint = materialPaint(choice, wallpaper);
  const [dockW, dockH] = dockSize("small");

  return (
    <Layout>
      <Caption><Name>{number}. {choice.name}</Name><Figures>{choice.figures}</Figures></Caption>
      <Ground style={{ w: PIECE_W, h: PIECE_H }}>
        <WallpaperField wallpaper={WALLPAPERS[wallpaper]} w={PIECE_W} h={PIECE_H} />
        <view role="none" style={{ abs: [20, 18] }}><RoundWindow width={430} height={250} sidebarWidth={150} material={paint} isActive={false} testID={`piece-${choice.id}-behind`} /></view>
        <view role="none" style={{ abs: [96, 78] }}><RoundWindow width={440} height={276} sidebarWidth={150} material={paint} isActive testID={`piece-${choice.id}-front`} /></view>
        <view role="none" style={{ abs: [462, 40] }}><RoundMenu material={paint} /></view>
        <view role="none" style={{ abs: [16, PIECE_H - dockH - 8] }}><RoundDock size="small" material={paint} /></view>
        <view role="none" style={{ abs: [16 + dockW + 20, PIECE_H - 88 - 12] }}><OpaqueWindow tone={opaquePaint(choice, wallpaper)} /></view>
      </Ground>
    </Layout>
  );
};
