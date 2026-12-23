// The desk of the title-bar entry (T828): on a wallpaper, two apps under the desktop's own title
// bar, one over the other, the one with focus in front. Both apps are drawn in one appearance, and
// the desktop's bars and shadows in one, whatever the canvas is in.
import type { FC } from "react";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { Poster } from "../materials/poster.tsx";
import { BarredWindow } from "./barredWindow.tsx";
import { PlainPage } from "./plainPage.tsx";

//
// Constants.
//

const SCENE_W = 560;
const SCENE_H = 420;

//
// Props.
//

interface BarSceneProps {
  /** The apps are drawn dark. */
  readonly isAppDark: boolean;
  /** The desktop draws their bars and shadows dark. */
  readonly isBarDark: boolean;
  /** The light line inside the windows' edges goes on around the apps' content. */
  readonly hasLineAllRound: boolean;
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

const Back = tiwi.view`
  absolute
  top-[28px]
  start-[28px]
  w-[400px]
  h-[250px]
`;

const Front = tiwi.view`
  absolute
  top-[120px]
  start-[110px]
  w-[410px]
  h-[260px]
`;

//
// Component.
//

export const BarScene: FC<BarSceneProps> = props => {
  const { isAppDark, isBarDark, hasLineAllRound, testID } = props;

  return (
    <Desk testID={testID}>
      <Poster w={SCENE_W} h={SCENE_H} seed={8} label="" />
      <Back>
        <BarredWindow title={t.string`Shopping List`} isAppDark={isAppDark} isBarDark={isBarDark} hasLineAllRound={hasLineAllRound} isActive={false}>
          <PlainPage heading={t`Shopping List`} body={t`Bread, olives, two lemons, coffee for the week.`} />
        </BarredWindow>
      </Back>
      <Front>
        <BarredWindow title={t.string`Notes for Sunday`} isAppDark={isAppDark} isBarDark={isBarDark} hasLineAllRound={hasLineAllRound} isActive>
          <PlainPage heading={t`Notes for Sunday`} body={t`The train leaves at nine. Bring the small tent, the blue rope and something warm for the evening; the hut has blankets but no stove.`} />
        </BarredWindow>
      </Front>
    </Desk>
  );
};
