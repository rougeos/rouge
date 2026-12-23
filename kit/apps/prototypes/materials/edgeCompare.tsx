// The window's edge in light, today's one line beside the double line (T612, iteration 2;
// edge-lines.ts), where it has to work: over the Warm wallpaper, over the Gray one, and over
// another light window, whose top edge the front one's crosses (the case T622 was opened for: two
// light windows that blend at the top). The windows are as the owner settled them: the material,
// tinted by the whole picture at the strongest step. In dark both columns are the same, today's
// two lines, to compare the effect with.
//
// "Today" is the window as the canvas draws it. An app's window on the real desktop has less: its
// frame draws no line, and the compositor asks for the light shadow in both appearances, which has
// none either (T622).
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr, t, type Text } from "@rouge-kit/intl";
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

const EDGES: EdgeLook[] = ["today", "double"];
const GROUNDS: Ground[] = [
  { name: t`On Warm`, wallpaper: "warm", hasWindow: false },
  { name: t`On Gray`, wallpaper: "gray", hasWindow: false },
  { name: t`Over another window`, wallpaper: "gray", hasWindow: true },
];
const SCENE_W = 700, SCENE_H = 290;
// The window behind, as wide as the Files example is: it runs past the scene's end edge.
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
          {EDGES.map(edge => (
            <Case key={edge}>
              <Title>{g.name}{" · "}{edge === "today" ? <Tr>Today in the canvas</Tr> : <Tr>Double line</Tr>}</Title>
              <Scene style={{ w: SCENE_W, h: SCENE_H }}>
                <WallpaperField wallpaper={WALLPAPERS[g.wallpaper]} w={SCENE_W} h={SCENE_H} />
                {g.hasWindow ? (
                  <Place role="none" style={{ abs: [30, 24] }}>
                    <TintedWindow app="files" w={BACK_W} h={330} chrome={chrome(g.wallpaper)} edge={edge} isActive={false} testID={`edge-${i}-${edge}-back`} />
                  </Place>
                ) : undefined}
                <Place role="none" style={{ abs: g.hasWindow ? [110, 116] : [60, 40] }}>
                  <TintedWindow app="messages" w={560} h={g.hasWindow ? 330 : 210} chrome={chrome(g.wallpaper)} edge={edge} isActive testID={`edge-${i}-${edge}`} />
                </Place>
              </Scene>
            </Case>
          ))}
        </Pair>
      ))}
    </Layout>
  );
};
