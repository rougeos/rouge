// A window of the minimize round with all that is in it (T1941): Files, Messages, or the film. The live
// window and its picture are both this, so that one can take the other's place unseen.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { WindowFrame } from "@rouge-kit/components";
import { Files } from "../files/files.tsx";
import { Messages } from "../messages/messages.tsx";
import type { DockWindow } from "../dock/useDockDesktop.ts";
import { Movie } from "./movie.tsx";

//
// Constants.
//

/** The film's place in its window: under the title bar, over a strip for its controls. In points. */
export const FILM = { top: 38, bottom: 36 };

//
// Props.
//

interface WindowInsideProps {
  readonly window: DockWindow;
  readonly width: number;
  readonly height: number;
  readonly isActive: boolean;
  readonly testID: string;
  readonly onMinimize: () => void;
  readonly onZoom: () => void;
}

//
// Style.
//

const Player = tiwi.view`
  absolute
  inset-0
  bg-black
`;

const Film = tiwi.view`
  absolute
`;

//
// Component.
//

export const WindowInside: FC<WindowInsideProps> = props => {
  const { window, width, height, isActive, testID, onMinimize, onZoom } = props;
  // Nothing is closed on this page: the three windows are what it is for.
  const stay = () => {};
  if (window.app === "files") {
    return <Files width={width} height={height} isActive={isActive} testID={testID} onClose={stay} onMinimize={onMinimize} onZoom={onZoom} />;
  }
  if (window.app === "messages") {
    return <Messages start={4} width={width} height={height} isActive={isActive} testID={testID} onClose={stay} onMinimize={onMinimize} onZoom={onZoom} />;
  }
  return (
    <WindowFrame title={window.title} width={width} height={height} isActive={isActive} testID={testID} onClose={stay} onMinimize={onMinimize} onZoom={onZoom}>
      <Player role="none">
        <Film role="none" style={{ abs: [0, 0], w: width, h: height - FILM.top - FILM.bottom }}><Movie /></Film>
      </Player>
    </WindowFrame>
  );
};
