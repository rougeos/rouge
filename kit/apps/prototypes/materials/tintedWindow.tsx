// One window of T612's exploration: Files or Messages in the library's drawn frame, its chrome in
// the style it is given (tinted by the wallpaper: wallpaper-tint.ts, `chromeStyle`). Used by the
// tinted desktop (tintDesktop.tsx).
import type { FC, RefObject } from "react";
import type { HostNode } from "@rouge-kit/react";
import { WindowChromeContext } from "@rouge-kit/components";
import { Files } from "../files/files.tsx";
import { Messages } from "../messages/messages.tsx";
import type { WindowId } from "./desktop.ts";

//
// Props.
//

interface TintedWindowProps {
  readonly app: WindowId;
  readonly w: number;
  readonly h: number;
  /** The chrome's paint, as a style (`chromeStyle`). */
  readonly chrome: Record<string, unknown>;
  readonly isActive: boolean;
  readonly testID: string;
  /** Set to the title bar's element, the handle the window is dragged by. */
  readonly barRef: RefObject<HostNode | null>;
}

//
// Component.
//

export const TintedWindow: FC<TintedWindowProps> = props => {
  const { app, w, h, chrome, isActive, testID, barRef } = props;
  return (
    <WindowChromeContext.Provider value={{ material: chrome, barRef }}>
      {app === "files"
        ? <Files width={w} height={h} isActive={isActive} testID={testID} />
        : <Messages start={4} width={w} height={h} isActive={isActive} testID={testID} />}
    </WindowChromeContext.Provider>
  );
};
