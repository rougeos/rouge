// A window's own shadow, seen through its material (T490): the same Files window twice over the
// same poster. "Today": the canvas painted the window's shadow under the window as well, and the
// translucent bar and sidebar showed it, darker than the material. "Without it": the shadow is
// outside the window only. Today's is made here by the part of the shadow that lies inside the
// window, drawn behind it: the library's window has none since T490.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Column, Row, Text, WindowChromeContext } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { Files } from "../files/files.tsx";
import { FIXTURE, NOW } from "../files/fixture.ts";
import { MATERIAL } from "./material.ts";
import { Poster } from "./poster.tsx";

//
// Constants.
//

const W = 800, H = 480, PAD = 60;

//
// Props.
//

interface SideProps {
  readonly caption: string;
  /** The part of the window's shadow that lies under the window is painted too. */
  readonly hasShadowUnder: boolean;
  readonly testID: string;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-3
`;

const Pair = tiwi(Row)`
  gap-6
`;

const Side = tiwi(Column)`
  gap-2
`;

const Ground = tiwi.view`
  relative
  overflow-hidden
  rounded-xl
`;

// Clipped to the window's own outline: what is left of the shadow inside is its part under the
// window, and nothing of it shows outside.
const Under = tiwi.view`
  overflow-hidden
  rounded-window
  corner-continuous
`;

const Caster = tiwi.view`
  w-full
  h-full
  rounded-window
  corner-continuous
  shadow-window
`;

//
// Component.
//

const WindowSide: FC<SideProps> = props => {
  const { caption, hasShadowUnder, testID } = props;

  return (
    <Side>
      <Text $weight="medium">{caption}</Text>
      <Ground style={{ w: W + 2 * PAD, h: H + 2 * PAD }}>
        <Poster w={W + 2 * PAD} h={H + 2 * PAD} seed={8} label="" />
        {hasShadowUnder ? <Under style={{ abs: [PAD, PAD], w: W, h: H }}><Caster /></Under> : undefined}
        <view style={{ abs: [PAD, PAD] }}>
          <WindowChromeContext.Provider value={{ material: MATERIAL }}>
            <Files width={W} height={H} testID={testID} />
          </WindowChromeContext.Provider>
        </view>
      </Ground>
    </Side>
  );
};

export const WindowShadowUnder = entry("Materials: a window's shadow under its own material (compare)", () => (
  <Page>
    <Pair>
      <WindowSide caption="Today" hasShadowUnder testID="under-today" />
      <WindowSide caption="Without it" hasShadowUnder={false} testID="under-without" />
    </Pair>
  </Page>
), { group: "Lab/Materials", size: [2 * (W + 2 * PAD) + 24 + 48, H + 2 * PAD + 80], padding: 24, db: FIXTURE, now: NOW });
