// One display of the locked screen: a surface over all of it, with what is drawn in it for its size.
//
// Only the elements that ask for it hear the pointer: elsewhere there is nothing to press, and the
// compositor shows no other cursor. It never has the keyboard, which the compositor keeps for itself.
//
// It is on its own display or nowhere: on another it would take the place of the one there.
//
// Nothing is seen through it: it is black under all that is drawn in it, and never fades itself. The
// compositor, which fades it over the desktop, goes by that (desktop/compositor/README.md, "The moves").
import type { FC, ReactNode } from "react";
import { ShellSurface } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useDrawnSize } from "./useDrawnSize.ts";

//
// Constants.
//

/** The name of its surface on this display. */
export const lockSurface = (display: string): string => `lock-${display}`;

//
// Props.
//

interface LockDisplayProps {
  readonly display: string;
  /** The picture, for the display's size in points. */
  readonly children: (w: number, h: number) => ReactNode;
  readonly onDrawn: (surface: string, isDrawn: boolean) => void;
}

//
// Style.
//

const Layout = tiwi.view`
  size-full
  bg-black
`;

//
// Component.
//

export const LockDisplay: FC<LockDisplayProps> = props => {
  const { display, children, onDrawn } = props;
  const surface = lockSurface(display);
  const { box, size } = useDrawnSize(surface, onDrawn);

  return (
    <ShellSurface name={surface} display={display} isDisplayRequired isOpaque level="aboveAll" keyboard="never" pointer="regions">
      <Layout ref={box} role="none">
        {size ? children(size.width, size.height) : undefined}
      </Layout>
    </ShellSurface>
  );
};
