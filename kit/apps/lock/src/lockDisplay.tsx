// One display of the locked screen: a surface over all of it, with what is drawn in it for its size.
//
// Only the elements that ask for it hear the pointer: elsewhere there is nothing to press, and the
// compositor shows no other cursor. It never has the keyboard, which the compositor keeps for itself.
//
// It is on its own display or nowhere: on another it would take the place of the one there.
//
// Nothing is seen through it: it is black under all that is drawn in it, and never fades itself. The
// compositor, which fades it over the desktop, goes by that (desktop/compositor/README.md, "The moves").
import { useEffect, useRef, type FC, type ReactNode } from "react";
import { ShellSurface, useViewSize, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface LockDisplayProps {
  readonly name: string;
  /** The picture, for the display's size in points. */
  readonly children: (w: number, h: number) => ReactNode;
  readonly onDrawn: (name: string, isDrawn: boolean) => void;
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
  const { name, children, onDrawn } = props;
  const box = useRef<HostNode>(null);
  const size = useViewSize(box);
  const isSized = size !== undefined;

  useEffect(() => {
    if (!isSized) {
      return undefined;
    }
    onDrawn(name, true);
    return () => onDrawn(name, false);
  }, [name, isSized, onDrawn]);

  return (
    <ShellSurface name={`lock-${name}`} display={name} isDisplayRequired isOpaque level="aboveAll" keyboard="never" pointer="regions">
      <Layout ref={box} role="none">
        {size ? children(size.width, size.height) : undefined}
      </Layout>
    </ShellSurface>
  );
};
