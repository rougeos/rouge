// A desk for the window-edge comparison (T622): three app windows on a wallpaper, each drawing
// its own header (no title bar from the compositor), with one candidate edge (edgeWindow.tsx),
// in the canvas's appearance. The active window in front: its top edge runs over the body of the
// window behind at the start (its sidebar, the header's tone, then its content), over the
// wallpaper, then over the header of a second window behind at the end. The windows are the
// Files and Messages prototypes, as the desktop prototypes show them.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Files } from "../files/files.tsx";
import { Poster } from "../materials/poster.tsx";
import { Messages } from "../messages/messages.tsx";
import { EdgeWindow, type ShadowLayer } from "./edgeWindow.tsx";

//
// Constants.
//

const SCENE_W = 920;
const SCENE_H = 400;

//
// Props.
//

interface EdgeSceneProps {
  /** Candidates A and C: the layer cast round every window besides its shadow, or none. */
  readonly extraShadow: ShadowLayer | undefined;
  /** Candidate B: the frame's own hairline on every window's edge. */
  readonly hasRing?: boolean;
  readonly testID: string;
}

//
// Style.
//

const Desk = tiwi.view`
  relative
  w-[920px]
  h-[400px]
  overflow-hidden
  rounded-lg
  corner-continuous
`;

const BackStart = tiwi.view`
  absolute
  top-[20px]
  start-[20px]
  w-[520px]
  h-[340px]
`;

const BackEnd = tiwi.view`
  absolute
  top-[124px]
  start-[590px]
  w-[310px]
  h-[250px]
`;

const Front = tiwi.view`
  absolute
  top-[150px]
  start-[150px]
  w-[600px]
  h-[240px]
`;

//
// Component.
//

export const EdgeScene: FC<EdgeSceneProps> = props => {
  const { extraShadow, hasRing, testID } = props;

  return (
    <Desk testID={testID}>
      <Poster w={SCENE_W} h={SCENE_H} seed={8} label="" />
      <BackStart>
        <EdgeWindow extraShadow={extraShadow} hasRing={hasRing}>
          <Files isAppWindow testID={`${testID}-back-start`} />
        </EdgeWindow>
      </BackStart>
      <BackEnd>
        <EdgeWindow extraShadow={extraShadow} hasRing={hasRing}>
          <Messages isAppWindow start={null} testID={`${testID}-back-end`} />
        </EdgeWindow>
      </BackEnd>
      <Front>
        <EdgeWindow extraShadow={extraShadow} isActive hasRing={hasRing}>
          <Messages isAppWindow testID={`${testID}-front`} />
        </EdgeWindow>
      </Front>
    </Desk>
  );
};
