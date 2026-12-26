// The desk of the title-bar entry (T828): on a wallpaper, one of our own windows and a window of an
// app that draws no header, under the desktop's title bar, one over the other. Both are the
// library's WindowFrame, so that there is one window and not two: its edge, corners, shadow,
// controls and bar. The other app's content is under its bar from edge to edge; ours has its content
// on the card. The other app's bar is one of the standard's two (`isBarAsOurs`).
import type { FC } from "react";
import { Toolbar, ToolbarTitle, WindowContent, WindowFrame } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { Poster } from "../materials/poster.tsx";
import { PlainPage } from "./plainPage.tsx";

//
// Constants.
//

const SCENE_W = 560;
const SCENE_H = 420;
const BACK = { width: 400, height: 250 };
const FRONT = { width: 410, height: 260 };

//
// Props.
//

interface BarSceneProps {
  /** Both windows are drawn dark, whatever the canvas is in. */
  readonly isDark: boolean;
  /** Our own window is the one in front, with focus. */
  readonly isOursInFront: boolean;
  /** The other app's bar is as our own windows' with a toolbar: 44 high, the title beside the
   *  controls. Else as our windows' with a title alone: 38 high, the title centered. */
  readonly isBarAsOurs: boolean;
  readonly testID: string;
}

//
// Style.
//

const Desk = tiwi.view`
  relative
  w-[560px]
  h-[420px]
  overflow-hidden
  rounded-lg
  corner-continuous
`;

const Place = tiwi.view`
  absolute

  ${{
    at: {
      back: `
        top-[28px]
        start-[28px]
      `,
      front: `
        top-[120px]
        start-[110px]
      `,
    },
  }}
`;

//
// Component.
//

export const BarScene: FC<BarSceneProps> = props => {
  const { isDark, isOursInFront, isBarAsOurs, testID } = props;
  const [oursSize, otherSize] = isOursInFront ? [FRONT, BACK] : [BACK, FRONT];
  const ours = (
    <Place key="ours" $at={isOursInFront ? "front" : "back"}>
      <WindowFrame title={t`Our own window`} layout="unified" isActive={isOursInFront} width={oursSize.width} height={oursSize.height}
        toolbar={<Toolbar label={t`Our own window`}><ToolbarTitle title={t`Our own window`} /></Toolbar>}>
        <WindowContent isAlone>
          <PlainPage heading={t`Shopping List`} body={t`Bread, olives, two lemons, coffee for the week.`} />
        </WindowContent>
      </WindowFrame>
    </Place>
  );
  const other = (
    <Place key="other" $at={isOursInFront ? "back" : "front"}>
      <WindowFrame title={t`Another maker's app`} layout="unified" isActive={!isOursInFront} width={otherSize.width} height={otherSize.height}
        toolbar={isBarAsOurs ? <Toolbar label={t`Another maker's app`}><ToolbarTitle title={t`Another maker's app`} /></Toolbar> : undefined}>
        <PlainPage heading={t`Notes for Sunday`} body={t`The train leaves at nine. Bring the small tent, the blue rope and something warm for the evening; the hut has blankets but no stove.`} />
      </WindowFrame>
    </Place>
  );

  return (
    <Desk appearance={isDark ? "dark" : "light"} testID={testID}>
      <Poster w={SCENE_W} h={SCENE_H} seed={8} label="" />
      {isOursInFront ? [other, ours] : [ours, other]}
    </Desk>
  );
};
