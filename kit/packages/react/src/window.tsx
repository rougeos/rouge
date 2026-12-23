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
import { claimWindow, loadWindow, releaseWindow, showWindow, sizeWindow, type WindowClaim } from "./reconciler.ts";

//
// Props.
//

/** The size of a window's content, in points: the area inside its title bar and insets, which the
 *  framework adds. */
export interface ContentSize {
  readonly width: number;
  readonly height: number;
  /** Whether a size too big for the screen is made smaller in proportion, as a picture is;
   *  otherwise each side is cut on its own, as a text document wants. Default false. */
  readonly isProportional?: boolean;
}

export interface WindowProps {
  /** The person closed the window (its close button, the window menu, a shortcut). Its content
   *  has been taken down; the app removes the `<Window>` here, and forgets the window if it keeps
   *  windows (D501: a close the person asks for retires it). Until it is removed and rendered
   *  again, it draws nothing. */
  readonly onClose: () => void;
  /** Whether the app shows the window; default true. False hides it, and its content is not
   *  mounted meanwhile (the children render only while it is shown); at a visible start it keeps
   *  the window the process started with from showing (the app wants none for that start). Set
   *  again to true, it shows the window and mounts its content, unless the person closed it. */
  readonly isShown?: boolean;
  /** The window shows its loading state: what is drawn is the window's frame and what is known (a
   *  title, a sidebar, a placeholder), never an empty window. A new window waits for its content
   *  while this is true, up to 150 ms from its first render, so that it opens on what it is for;
   *  past that, it shows the loading state. Once shown, a window is never hidden by it. */
  readonly isLoading?: boolean;
  /** The size of the window's content when it is first shown: a picture's own size, a page's. The
   *  title bar, the insets and a sidebar are added to it, and the window is held to the room on the
   *  screen and to `kit.minSize`. The last value given before the window is shown counts; a later
   *  one does nothing. Left out, the window opens at `kit.size`. */
  readonly initialContentSize?: ContentSize;
  /** The window's content, mounted while the window is open. */
  readonly children?: ReactNode;
}

//
// Component.
//

export const Window: FC<WindowProps> = props => {
  const { isShown = true, isLoading = false, initialContentSize, onClose, children } = props;

  const [isOpen, setOpen] = useState(true);
  const closeRef = useRef(onClose);
  const claimRef = useRef<WindowClaim | undefined>(undefined);
  const isClosedRef = useRef(false);
  const isShownRef = useRef(isShown);
  const isLoadingRef = useRef(isLoading);
  const contentSizeRef = useRef(initialContentSize);

  useLayoutEffect(() => {
    closeRef.current = onClose;
  });

  useLayoutEffect(() => {
    const claim = claimWindow(() => {
      isClosedRef.current = true;
      setOpen(false);
      closeRef.current();
    }, isShownRef.current, isLoadingRef.current, isClosedRef.current, contentSizeRef.current);
    claimRef.current = claim;
    if (!claim) setOpen(false);
    return () => {
      claimRef.current = undefined;
      if (claim) releaseWindow(claim);
    };
  }, []);

  useLayoutEffect(() => {
    isShownRef.current = isShown;
    if (claimRef.current && claimRef.current.isShown !== isShown) showWindow(claimRef.current, isShown);
  }, [isShown]);

  useLayoutEffect(() => {
    isLoadingRef.current = isLoading;
    if (claimRef.current && claimRef.current.isLoading !== isLoading) loadWindow(claimRef.current, isLoading);
  }, [isLoading]);

  useLayoutEffect(() => {
    contentSizeRef.current = initialContentSize;
    if (claimRef.current && claimRef.current.contentSize !== initialContentSize) sizeWindow(claimRef.current, initialContentSize);
  }, [initialContentSize?.width, initialContentSize?.height, initialContentSize?.isProportional]);

  return isOpen && isShown ? children : null;
};
