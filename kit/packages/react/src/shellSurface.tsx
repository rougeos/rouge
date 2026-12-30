// A surface of the desktop's own: a piece of the screen attached to the display rather than a
// window the user places (the background, a bar, a dock, an overlay, the launcher's panel). It
// is an element at the top of the tree of an app declared without a window (`"hasWindow": false`
// in the `kit` section of its package.json). Mounted, it is shown; removed, it is gone; its props
// change it while it is shown. Its size is its content's on the axes the display does not decide,
// or its declared thickness across its edge (docs/shell-surfaces.md). Only the desktop's own processes get one: elsewhere the app exits with
// status 69 and one line saying why.
import { useContext, useLayoutEffect, useRef, useState, type FC, type ReactNode } from "react";
import { newSurface } from "./displayScale.ts";
import type { CompiledStyle } from "./elements.ts";
import type { HostNode } from "./reconciler.ts";
import { ReservedSurfaces, type ReservedSurface } from "./reservedSurfaces.ts";
import { mountShellSurface, SurfaceContext } from "./surfaces.ts";

//
// Props.
//

export interface ShellSurfaceProps {
  /** What the surface is (`background`, `menu-bar`), unique in the app: for the compositor's
   *  rules, the inspect interface and the tests. */
  readonly name: string;
  /** What it sits between: under everything (`background`), above the background and under the
   *  windows (`belowWindows`), above the windows (`aboveWindows`), or above everything, full-screen
   *  windows included (`aboveAll`). */
  readonly level: "background" | "belowWindows" | "aboveWindows" | "aboveAll";
  /** The edge of the display it is attached to; none: it fills the display. */
  readonly edge?: "top" | "bottom" | "left" | "right";
  /** Where it sits along its edge: the whole length (`stretch`, the default), or its content's
   *  length at the `start`, `center` or `end`. */
  readonly align?: "stretch" | "start" | "center" | "end";
  /** Points between it and its edge. */
  readonly offset?: number;
  /** Windows are kept out of its thickness plus its offset, from its first frame on. A surface
   *  that reserves space declares its `thickness`; without one it is not shown, and a line says
   *  why. */
  readonly isSpaceReserved?: boolean;
  /** Its size across its edge, in points (a bar's height, a side panel's width), fixed: content
   *  that needs more is clipped, and a line says so once. Required with `isSpaceReserved`, so
   *  that the space is reserved before anything is drawn. None: its content's size. */
  readonly thickness?: number;
  /** With `isSpaceReserved`: the part of the thickness, from the edge, that windows are kept
   *  out of, when less than the whole (a bar 28 points tall whose surface is taller, for what
   *  grows out of it). More than the thickness, or not more than 0: it is not shown, and a line
   *  says why. None: the whole thickness. */
  readonly reservedThickness?: number;
  /** When it has the keyboard: `never` (the default), when pressed (`onPress`), or the whole time
   *  it is shown (`whileShown`), given back when it is removed. */
  readonly keyboard?: "never" | "onPress" | "whileShown";
  /** Whether presses stop at it (`all`, the default), go through to what is under it (`none`),
   *  or stop only at the elements inside it that take the pointer (`regions`: `takesPointer`),
   *  going through elsewhere. */
  readonly pointer?: "all" | "none" | "regions";
  /** The display it is on, by name; none: the main display. */
  readonly display?: string;
  /** It is on `display` or nowhere: not shown while there is none of that name, and not on the main
   *  one meanwhile. */
  readonly isDisplayRequired?: boolean;
  /** The app's word that every pixel of it is covered, by something opaque, from its first picture on and
   *  at all times: nothing behind it is drawn, and the display server may count on that. Where it is not
   *  so, what is seen there is what was there before. */
  readonly isOpaque?: boolean;
  /** The display server closed it (its display went away). */
  readonly onClose?: () => void;
  readonly className?: string;
  readonly style?: CompiledStyle;
  readonly testID?: string;
  readonly children?: ReactNode;
}

//
// Component.
//

export const ShellSurface: FC<ShellSurfaceProps> = props => {
  const { name, level, edge, align, offset, isSpaceReserved, thickness, reservedThickness, keyboard, pointer, display, isDisplayRequired, isOpaque, onClose, className, style, testID, children } = props;

  // Only what is given goes on the wire: the core takes a missing field as its default.
  const given = { edge, align, offset, reserves: isSpaceReserved, thickness, reservedThickness, keyboard, pointer, display, needsDisplay: isDisplayRequired, opaque: isOpaque };
  const shell = { name, level, ...Object.fromEntries(Object.entries(given).filter(([, v]) => v !== undefined)) };

  // What the backend tells of it reaches the components in it.
  const element = useRef<HostNode>(null);
  const [surface] = useState(newSurface);
  useLayoutEffect(() => (element.current ? mountShellSurface(element.current.id, surface) : undefined), [surface]);

  // The part it is in keeps its space while the part is away (part.tsx).
  const reserved = useContext(ReservedSurfaces);
  const kept = isSpaceReserved ? JSON.stringify(shell) : undefined;
  useLayoutEffect(() => {
    if (!reserved || !kept) return;
    const key = {};
    reserved.set(key, JSON.parse(kept) as ReservedSurface);
    return () => {
      reserved.delete(key);
    };
  }, [reserved, kept]);

  return (
    <shell_surface ref={element} shell={shell} onDismiss={onClose} testID={testID} className={className} style={style}>
      <SurfaceContext value={surface}>{children}</SurfaceContext>
    </shell_surface>
  );
};
