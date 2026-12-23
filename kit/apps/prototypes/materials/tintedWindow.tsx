// One window of T612's exploration: Files or Messages in the library's drawn frame, its chrome in
// the style it is given (tinted by the wallpaper: wallpaper-tint.ts, `chromeStyle`), and its edge
// as today or with the double line tried in light (edge-lines.ts). Used by the tinted desktop
// (tintDesktop.tsx) and by the comparison of the two edges (edgeCompare.tsx).
import type { FC } from "react";
import type { TrackEvent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { WindowChromeContext } from "@rouge-kit/components";
import { Files } from "../files/files.tsx";
import { Messages } from "../messages/messages.tsx";
import type { WindowId } from "./desktop.ts";
import { outsideLine, insideLine, type EdgeLook } from "./edge-lines.ts";

//
// Props.
//

interface TintedWindowProps {
  readonly app: WindowId;
  readonly w: number;
  readonly h: number;
  /** The chrome's paint, as a style (`chromeStyle`). */
  readonly chrome: Record<string, unknown>;
  readonly edge: EdgeLook;
  readonly isActive: boolean;
  readonly testID: string;
  /** The title bar's press, followed until release, to move the window by; without it, it stays. */
  readonly onBarTrack?: (e: TrackEvent) => void;
}

//
// Style.
//

const Layout = tiwi.view`
  relative
`;

// A clear box under the window with its corners, that casts the outside line.
const Outside = tiwi.view`
  absolute
  inset-0
  rounded-window
  corner-continuous
`;

//
// Component.
//

export const TintedWindow: FC<TintedWindowProps> = props => {
  const { app, w, h, chrome, edge, isActive, testID, onBarTrack } = props;
  return (
    <Layout role="none" style={{ w, h }}>
      {edge === "today" ? undefined : <Outside role="none" style={outsideLine(edge)} />}
      <WindowChromeContext.Provider value={{ material: { ...chrome, ...insideLine(edge) }, onBarTrack }}>
        {app === "files"
          ? <Files width={w} height={h} isActive={isActive} testID={testID} />
          : <Messages start={4} width={w} height={h} isActive={isActive} testID={testID} />}
      </WindowChromeContext.Provider>
    </Layout>
  );
};
