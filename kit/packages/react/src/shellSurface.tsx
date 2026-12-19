// A surface of the desktop's own: a piece of the screen attached to the display rather than a
// window the user places (the background, a bar, a dock, an overlay, the launcher's panel). It
// is an element at the top of the tree of an app declared without a window (`"hasWindow": false`
// in the `kit` section of its package.json). Mounted, it is shown; removed, it is gone; its props
// change it while it is shown. Its size is its content's on the axes the display does not decide
// (docs/shell-surfaces.md). Only the desktop's own processes get one: elsewhere the app exits with
// status 69 and one line saying why.
import type { FC, ReactNode } from "react";
import type { CompiledStyle } from "./elements.ts";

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
  /** Windows are kept out of its size across its edge, plus its offset, as laid out. */
  readonly isSpaceReserved?: boolean;
  /** When it has the keyboard: `never` (the default), when pressed (`onPress`), or the whole time
   *  it is shown (`whileShown`), given back when it is removed. */
  readonly keyboard?: "never" | "onPress" | "whileShown";
  /** Whether presses stop at it (`all`, the default) or go through to what is under it (`none`). */
  readonly pointer?: "all" | "none";
  /** The display it is on, by name; none: the main display. */
  readonly display?: string;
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
  const { name, level, edge, align, offset, isSpaceReserved, keyboard, pointer, display, onClose, className, style, testID, children } = props;

  // Only what is given goes on the wire: the core takes a missing field as its default.
  const given = { edge, align, offset, reserves: isSpaceReserved, keyboard, pointer, display };
  const shell = { name, level, ...Object.fromEntries(Object.entries(given).filter(([, v]) => v !== undefined)) };

  return (
    <shell_surface shell={shell} onDismiss={onClose} testID={testID} className={className} style={style}>
      {children}
    </shell_surface>
  );
};
