// The desk of the window-edge entry (T622): two app windows on a wallpaper, each drawing its own
// header (no title bar from the compositor), on the window material. The one with focus is in
// front, and its top edge runs over the sidebar of the window behind (the tone of its own header,
// where the two were lost in one another), over that window's content, then over the wallpaper.
// The windows are the Files and Messages prototypes, as the Materials desktop shows them.
import type { FC } from "react";
import { WindowChromeContext } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { Files } from "../files/files.tsx";
import { MATERIAL } from "../materials/material.ts";
import { Poster } from "../materials/poster.tsx";
import { Messages } from "../messages/messages.tsx";
import { EdgeWindow, type EdgeOutline } from "./edgeWindow.tsx";

//
// Constants.
//

const SCENE_W = 1000;
const SCENE_H = 620;
const CHROME = { material: MATERIAL };

//
// Props.
//

interface EdgeSceneProps {
  /** The line outside both windows, with the one inside; none: the edge before T622. */
  readonly outline?: EdgeOutline;
  readonly testID: string;
}

//
// Style.
//

const Desk = tiwi.view`
  relative
  w-[1000px]
  h-[620px]
  overflow-hidden
  rounded-lg
  corner-continuous
`;

const Back = tiwi.view`
  absolute
  top-[32px]
  start-[32px]
  w-[700px]
  h-[420px]
`;

const Front = tiwi.view`
  absolute
  top-[170px]
  start-[150px]
  w-[660px]
  h-[400px]
`;

//
// Component.
//

export const EdgeScene: FC<EdgeSceneProps> = props => {
  const { outline, testID } = props;

  return (
    <Desk testID={testID}>
      <Poster w={SCENE_W} h={SCENE_H} seed={8} label="" />
      <WindowChromeContext.Provider value={CHROME}>
        <Back>
          <EdgeWindow outline={outline}>
            <Files isAppWindow testID={`${testID}-back`} />
          </EdgeWindow>
        </Back>
        <Front>
          <EdgeWindow outline={outline} isActive>
            <Messages isAppWindow testID={`${testID}-front`} />
          </EdgeWindow>
        </Front>
      </WindowChromeContext.Provider>
    </Desk>
  );
};
