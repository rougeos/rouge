// The window's double edge in light, with its outside line in black at 22% beside a gray at 60%
// (T612; edge-lines.ts): the owner asked for one version with "a less dark color, but less
// transparency too". Over the Warm and the Night wallpapers, and over another light window on Gray,
// whose top edge the front one's crosses (the case T622 was opened for: two light windows that
// blend at the top). Night is there because a solid gray is lighter than a dark ground, where a
// see-through black never is. The windows are as the owner settled them: the material, tinted by
// the whole picture at the strongest step. In dark the two columns are the same, the theme's lines.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t, type Text } from "@rouge-kit/intl";
import { Column, Row } from "@rouge-kit/components";
import { DESKTOP_H, DESKTOP_W } from "./desktop.ts";
import type { EdgeLook } from "./edge-lines.ts";
import { TintedWindow } from "./tintedWindow.tsx";
import { WallpaperField } from "./wallpaperField.tsx";
import { STRENGTH, WALLPAPERS, chromeStyle, windowSample, type WallpaperId } from "./wallpaper-tint.ts";

//
// Types.
//

interface Ground {
  readonly name: Text;
  readonly wallpaper: WallpaperId;
  /** Another window is behind the front one. */
  readonly hasWindow: boolean;
}

//
// Constants.
//

const EDGES: { look: EdgeLook; name: Text }[] = [
  { look: "black", name: t`Black, 22%` },
  { look: "gray", name: t`Gray, 60%` },
];
const GROUNDS: Ground[] = [
  { name: t`On Warm`, wallpaper: "warm", hasWindow: false },
  { name: t`On Night`, wallpaper: "night", hasWindow: false },
  { name: t`Over another window`, wallpaper: "gray", hasWindow: true },
];
const SCENE_W = 700, SCENE_H = 290;
// The window behind, wide enough for its columns: it runs past the scene's end edge.
const BACK_W = 760;

//
// Style.
//

const Layout = tiwi(Column)`
  gap-4
`;

const Pair = tiwi(Row)`
  gap-6
`;

const Case = tiwi(Column)`
  gap-1.5
`;

const Title = tiwi.text`
  text-xs
  font-medium
  text-secondary
`;

const Scene = tiwi.view`
  relative
  overflow-hidden
  rounded-lg
  corner-continuous
`;

const Place = tiwi.view`
  absolute
`;

//
// Component.
//

export const EdgeCompare: FC = () => {
  const chrome = (id: WallpaperId) =>
    chromeStyle("material", windowSample(WALLPAPERS[id], [DESKTOP_W, DESKTOP_H], "whole", [0, 0, 0, 0]), STRENGTH.strong);
  return (
    <Layout>
      {GROUNDS.map((g, i) => (
        <Pair key={i}>
          {EDGES.map(({ look, name }) => (
            <Case key={look}>
              <Title>{g.name}{" · "}{name}</Title>
              <Scene style={{ w: SCENE_W, h: SCENE_H }}>
                <WallpaperField wallpaper={WALLPAPERS[g.wallpaper]} w={SCENE_W} h={SCENE_H} />
                {g.hasWindow ? (
                  <Place role="none" style={{ abs: [30, 24] }}>
                    <TintedWindow app="files" w={BACK_W} h={330} chrome={chrome(g.wallpaper)} edge={look} isActive={false} testID={`edge-${i}-${look}-back`} />
                  </Place>
                ) : undefined}
                <Place role="none" style={{ abs: g.hasWindow ? [110, 116] : [60, 40] }}>
                  <TintedWindow app="messages" w={560} h={g.hasWindow ? 330 : 210} chrome={chrome(g.wallpaper)} edge={look} isActive testID={`edge-${i}-${look}`} />
                </Place>
              </Scene>
            </Case>
          ))}
        </Pair>
      ))}
    </Layout>
  );
};
