// The app's window, for an app that runs without one (`"runsWithoutWindow": true` in the `kit`
// section of its package.json; docs/app-structure.md, "An app that runs without a window"). Its
// window is open while a `<Window>` is mounted and open: rendered, it opens; removed, it closes;
// closed by the person, its content is taken down, `onClose` is called, and the process goes on.
// The app removes it there, and renders it again when it wants a window again. One at a time for
// now: a second is not drawn, and a line says so.
//
// In any other app the window is its process's: a `<Window>` renders its content, and the
// window's close ends the process as before (`onClosing`, reason `closed`).
import { useLayoutEffect, useRef, useState, type FC, type ReactNode } from "react";
import { claimWindow, releaseWindow } from "./reconciler.ts";

//
// Props.
//

export interface WindowProps {
  /** The person closed the window (its close button, the window menu, a shortcut). Its content
   *  has been taken down; the app removes the `<Window>` here, and forgets the window if it keeps
   *  windows (D501: a close the person asks for retires it). Until it is removed and rendered
   *  again, it draws nothing. */
  readonly onClose: () => void;
  /** The window's content, mounted while the window is open. */
  readonly children?: ReactNode;
}

//
// Component.
//

export const Window: FC<WindowProps> = props => {
  const { onClose, children } = props;

  const [isShown, setShown] = useState(true);
  const closeRef = useRef(onClose);

  useLayoutEffect(() => {
    closeRef.current = onClose;
  });

  useLayoutEffect(() => {
    const claim = claimWindow(() => {
      setShown(false);
      closeRef.current();
    });
    if (!claim) setShown(false);
    return () => {
      if (claim) releaseWindow(claim);
    };
  }, []);

  return isShown ? children : null;
};
