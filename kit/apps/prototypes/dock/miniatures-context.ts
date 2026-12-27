// The windows' own pictures for the dock (T1941), by the window's id. Without one a drawing of the
// window's parts stands in (windowMiniature.tsx).
import { createContext } from "react";
import type { DecodedImage } from "@rouge-kit/react";

//
// Types.
//

export interface Miniature {
  readonly light: DecodedImage;
  readonly dark: DecodedImage;
  /** The room around the window in its picture, for its shadow, as a share of the window's width. */
  readonly margin: number;
  /** Not here yet, or not any more: the window is on its way. */
  readonly isHere: boolean;
  /** It appears by itself, as no window travels to it. */
  readonly isAppearing: boolean;
}

export const MiniaturesContext = createContext<Readonly<Record<string, Miniature>>>({});
