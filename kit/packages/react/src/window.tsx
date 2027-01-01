// A window of the app. Rendered, it opens; removed, it closes; closed by the person, its content is
// taken down and `onClose` is called, where the app removes it. An app renders as many as it wants to
// show, each with an `id` of its own; a second with the `id` of one that is open is not drawn, and a
// line says so. The windows are parts of one tree: state above them is shared by all of them
// (docs/app-structure.md, "Several windows").
//
// An app that runs without a window (`"runsWithoutWindow": true` in the `kit` section of its
// package.json; docs/app-structure.md, "An app that runs without a window") goes on when the last one
// closes. Any other ends with it (`onClosing`, reason `closed`), and `onClose` is not called for that
// one; it has a window from its start on, which its first `<Window>` takes.
//
// It is an element at the top of the app's tree, never inside another one.
import { useContext, useLayoutEffect, useMemo, useRef, useState, type FC, type ReactNode } from "react";
import type { Text } from "@rouge-kit/intl";
import { newSurface } from "./displayScale.ts";
import { log } from "./platform.ts";
import { addWindowSignalListener, claimWindow, releaseWindow, showWindow, type HostNode, type WindowClaim, type CloseReason } from "./reconciler.ts";
import { mountSurface, SurfaceContext } from "./surfaces.ts";
import { closeWindow, holdOthersDialog, WindowActionsContext } from "./unfinishedWork.ts";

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

/** The size of a window, in points: all that the app draws, its title bar included. On a platform
 *  that draws a title bar of its own above the app, that bar is outside it. */
export interface WindowSize {
  readonly width: number;
  readonly height: number;
}

/** A window's width in points, and the height of what it shows: its `<WindowFit>` (the components')
 *  with what the window draws around its content. For `<Window size>` alone. */
export interface ContentHeightSize {
  readonly width: number;
  readonly height: "content";
}

/** Another program's window, as the desktop names it: what a request that comes from it says (`FileRequest.parent`,
 *  @rouge-kit/apps). For `<Window parent>` alone: never shown, and never logged. */
export interface WindowParent {
  readonly handle: string;
}

export interface WindowProps {
  /** The app's own name for the window (`browser`, a document's key), the same after a restart. An app
   *  with one window needs none. The same `id` is the same window: a `<Window>` that takes another's
   *  place in one commit, with its `id`, is drawn in the window that is there, which stays where the
   *  person put it.
   *
   *  By it the desktop knows the window again when the app opens it another time, and puts it back
   *  where it was, with the size it had. So it says nothing of what the window shows: a random one for
   *  each window that the app keeps, never a path or a title, and 125 bytes at most. It is given from
   *  the window's first render on; the desktop does not hear of a later one. The windows without an
   *  `id` have one place between them, that of the one used last. */
  readonly id?: string;
  /** What the window is called: where the desktop lists windows, in a platform's own title bar, and by
   *  a screen reader. What it shows, as its title bar says it: a folder's or a document's name. Left
   *  out, the app's name. */
  readonly title?: Text;
  /** The window that this one belongs to: it is shown over that one, and stays over it. For a dialog
   *  that another app asked for. Left out, or where that window is gone or the desktop cannot do it,
   *  the window is an ordinary one, and the app has nothing to do about it. */
  readonly parent?: WindowParent;
  /** Whether it holds the window it belongs to while it is open: that one takes no press and no key.
   *  Default false; without a `parent` it holds nothing. */
  readonly isModal?: boolean;
  /** Whether the desktop puts the window back where it was when the app opens it again; default true.
   *  False for one that belongs to a moment: a chooser, a Quick Look, a transfer. It opens as a new
   *  one each time, and no place is kept for it. Nor is one for a window with a `parent`. */
  readonly isRestorable?: boolean;
  /** Whether the window stays out of captures, from its first frame on; default false. A recording
   *  or a shared screen then shows a flat shape in its place, its menus and dialogs with it, it
   *  cannot be shared by itself, and no picture of it is kept for a restart. The person's own
   *  screenshot of this one window still shows it. A password field says this by itself, for the
   *  field alone, so an app says it only for a window whose whole content is private. It is no lock: a
   *  phone can photograph the screen. Our desktop alone heeds it; elsewhere, macOS included, it
   *  does nothing, and the desktop captures nothing yet. */
  readonly isHiddenFromCaptures?: boolean;
  /** Whether the person may close the window; default true. False for a window that has to stay
   *  while it is the one place to see work under way: its close control is disabled, a close by a
   *  key or a menu does nothing, and `onClose` is not called. The app says true again, or removes
   *  the `<Window>`, as soon as it can go. It is about this window only: a quit, a force quit and
   *  the session's end pass it by. While the app does not answer, the person can close it all the
   *  same. */
  readonly isClosable?: boolean;
  /** Whether the person may minimize the window; default true, as `isClosable`. */
  readonly isMinimizable?: boolean;
  /** The window is closed, and why. `closed`: the person closed this window (its close button, the
   *  window menu, a shortcut, Close Window). `quit`: they quit the app (its Quit command, Command-Q,
   *  the menu bar, the dock), or the session is ending; an app that stays without a window hears
   *  this for each of its windows, one that ends with its windows for each but the last, whose
   *  `onClosing` says `quit`. Its content has been taken down; the app removes the `<Window>` here.
   *  An app that keeps its windows (D501) forgets one that is `closed`, and keeps one that is `quit`,
   *  to open it again at the next start. Until it is removed and rendered
   *  again, it draws nothing.
   *
   *  While the app has work under way (`setUnfinishedWork`), the window stays on screen until the
   *  app has answered, at most half a second: a commit that takes this `<Window>` away and renders
   *  another, with a key of its own, has the new content in the same window. */
  readonly onClose: (reason: CloseReason) => void;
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
   *  screen and to its smallest size. The last value given before the window is shown counts; a later
   *  one does nothing. Left out, the window opens at `kit.size`. Where the desktop has a place for the
   *  window, the size it had there goes over this one: a window that shows something else each time
   *  says `isRestorable={false}`. */
  readonly initialContentSize?: ContentSize;
  /** The size the window is first shown at: the one the app kept from `onResizeEnd`. It goes over
   *  `initialContentSize` and `kit.size`, and is held to the room on the screen and to the smallest
   *  size. The last value given before the window is shown counts; a later one does nothing. Left
   *  out for a window the person has not resized. Where the desktop has a place for the window, the
   *  size it had there goes over this one. */
  readonly initialSize?: WindowSize;
  /** The size the app gives the window. It is shown at it, over `initialSize` and over the size the
   *  desktop had of it, and takes it again each time the value changes while it is open: the same
   *  window, with the same content, parent and focus. A new object with the same width and height is
   *  no change. The person may still resize the window, and keeps their size until the app gives
   *  another value. It is never told as `onResizeEnd`. It is held to `minSize` and to the room on the
   *  screen; where the platform lets an app say so, the top edge and the horizontal middle stay.
   *  While the window is maximized, tiled or full screen nothing happens; the last value counts once
   *  it floats again. Left out, the window keeps the size it has.
   *
   *  For a window that changes form while it is open. For one that only opens at a size the person
   *  chose before, `initialSize`.
   *
   *  Give a number for a height the app knows. `height: "content"` is for one that a text decides,
   *  such as a translated line that wraps: the window has a `<WindowFit>`, and takes its height
   *  again whenever that changes. The height is only known once the content is laid out, so for a
   *  moment the new content shows in the window as it was (two frames on Linux, one on macOS). With
   *  a number and no animation there is no such moment on Linux; macOS shows one frame of it
   *  for any new size. */
  readonly size?: WindowSize | ContentHeightSize;
  /** Whether changes of `size` while the window is open follow the standard resize motion.
   *  Default false. The first size and changes under reduced motion always take effect at once. */
  readonly shouldAnimateResize?: boolean;
  /** The smallest the window may be made, by the person or by the app. It may change while the
   *  window is open: a window smaller than its new minimum grows to it. For a window whose minimum
   *  depends on what it shows; one that is always the same is `kit.minSize`, which this goes over.
   *  Left out, that one, or 420 by 400 when the app declares none (lowered, on each side, to
   *  `kit.size`). */
  readonly minSize?: WindowSize;
  /** The first frame with this `<Window>`'s content is on the screen: once, and again only for one that
   *  was hidden or closed and is shown anew. A `<Window>` that takes over an open one (another `key`, the
   *  same `id` or not) hears it for its own content. The loading state counts as content. */
  readonly onShown?: () => void;
  /** The person resized the window by an edge or a corner, and has let go: its size now, for the
   *  app to keep and give back as `initialSize`. Only their own sizes are told: not the first one,
   *  nor one the framework or the desktop chose, nor a maximized, tiled or full-screen window's. To
   *  lay out by the size as it changes, follow an element (`useViewSize`). */
  readonly onResizeEnd?: (size: WindowSize) => void;
  /** The window's content, mounted while the window is open. */
  readonly children?: ReactNode;
}

//
// Component.
//

export const Window: FC<WindowProps> = props => {
  const {
    id, title, parent, isModal = false, isRestorable = true, isHiddenFromCaptures = false, isClosable = true, isMinimizable = true, isShown = true, isLoading = false,
    initialContentSize, initialSize, size, shouldAnimateResize = false, minSize, onClose, onShown, onResizeEnd, children,
  } = props;

  const [isOpen, setOpen] = useState(true);
  const element = useRef<HostNode>(null);
  const claimRef = useRef<WindowClaim | undefined>(undefined);
  const isClosedRef = useRef(false);
  const latest = useRef({ id, isShown, onClose, onShown, onResizeEnd });
  const hasSaidLateRef = useRef(false);

  useLayoutEffect(() => {
    if (process.env.NODE_ENV !== "production" && latest.current.id !== id && !hasSaidLateRef.current) {
      hasSaidLateRef.current = true;
      log("[react] <Window id>: another id than at its first render: the desktop knows the window by the first one, and puts it back by that");
    }
    latest.current = { id, isShown, onClose, onShown, onResizeEnd };
    if (claimRef.current) claimRef.current.id = id;
  });

  useLayoutEffect(() => {
    const claim = claimWindow({
      id: latest.current.id,
      element,
      isShown: latest.current.isShown,
      gone: () => {
        isClosedRef.current = true;
        setOpen(false);
      },
      told: reason => latest.current.onClose(reason),
      resized: size => latest.current.onResizeEnd?.(size),
    }, isClosedRef.current);
    claimRef.current = claim;
    if (!claim) setOpen(false);
    return () => {
      claimRef.current = undefined;
      if (claim) releaseWindow(claim);
    };
  }, []);

  useLayoutEffect(() => {
    if (claimRef.current && claimRef.current.isShown !== isShown) showWindow(claimRef.current, isShown);
  }, [isShown]);

  // What the backend tells of the window reaches the components in it, and what they ask of their
  // window is asked of this one.
  const isDrawn = isOpen && isShown;
  const [surface] = useState(newSurface);
  useLayoutEffect(() => (isDrawn && element.current ? mountSurface(element.current.id, surface) : undefined), [isDrawn, surface]);
  useLayoutEffect(() => (isDrawn ? addWindowSignalListener(({ kind }) => { if (kind === "shown") latest.current.onShown?.(); }, surface) : undefined), [isDrawn, surface]);
  const around = useContext(WindowActionsContext);
  // (A dialog over another program's window is no place to quit this one from: Command-Q there would
  // close other windows than the one in front.)
  const isOthersDialog = parent !== undefined;
  const actions = useMemo(() => around && { ...around, close: () => closeWindow(element.current?.id), isQuitByClose: !isOthersDialog && around.isQuitByClose, isQuitByKey: !isOthersDialog && around.isQuitByKey }, [around, isOthersDialog]);
  useLayoutEffect(() => (isOthersDialog ? holdOthersDialog(surface) : undefined), [isOthersDialog, surface]);

  if (!isDrawn) return null;
  return (
    <window ref={element} window={{ id, title, isClosable, isMinimizable, isLoading, initialSize, size, shouldAnimateResize, initialContentSize, minSize, parent, isModal, isRestorable, isHiddenFromCaptures }}>
      <SurfaceContext value={surface}>
        <WindowActionsContext value={actions}>{children}</WindowActionsContext>
      </SurfaceContext>
    </window>
  );
};
