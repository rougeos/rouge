// Where the desktop's dock has the small picture of a minimized window (T2393, docs/shell-surfaces.md, "A
// minimized window's picture"). Apart from the package's main entry, since it is for the dock and for no app:
// the compositor draws the picture and gives it to nobody.
import { createElement, type FC } from "react";
import type { CompiledStyle } from "./elements.ts";

//
// Props.
//

export interface WindowPicturePlaceProps {
  /** The compositor's number for the window (`ToldWindow.window`). */
  readonly window: number;
  /** Where what the dock draws stays in front of the picture: x, y, width, height and the radius of its
   *  corners, in points from this place's left top corner. */
  readonly front?: readonly [number, number, number, number, number];
  /** How much of the picture is taken away, 0 to 1: what the dock fades of its own does not fade it. */
  readonly fade?: number;
  readonly className?: string;
  readonly style?: CompiledStyle;
  readonly testID?: string;
}

//
// Component.
//

/** The picture fills it, over what the dock draws there and under its menus, cut to its corners (one radius,
 *  `corner-continuous`). */
export const WindowPicturePlace: FC<WindowPicturePlaceProps> = props => {
  const { window, front, fade = 0, className, ...place } = props;
  // (No JSX, whose types have no such property: so the compiled style goes where JSX puts it, in `tw`.)
  return createElement("view", { role: "none", windowPicture: { window, fade, ...(front && { front }) }, tw: className, ...place });
};
