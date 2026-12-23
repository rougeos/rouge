// The scale of the display a component is shown on (`useDisplayScale`), for an app that makes or
// reads pictures at the size they are shown. The backend tells the window's when it changes
// (docs/protocol.md, `displayscale`); an off-screen picture's is the one it was asked with.
import { createContext, useContext, useSyncExternalStore } from "react";
import { controller } from "./fakes.tsx";

// One value for the process's JavaScript thread, whichever copy of this module reads it (as
// closing.ts has its handlers): the scale last told, 1 before.
interface WindowScale {
  value: number;
  readonly listeners: Set<() => void>;
}
const windowScale = (): WindowScale => ((globalThis as any).__kitDisplayScale ??= { value: 1, listeners: new Set<() => void>() });

/** The scale of the off-screen picture a tree is rendered for (reconciler.ts, batchOf). */
export const PictureScale = createContext<number | undefined>(undefined);

/** The backend's `displayscale`: the components that read it render again. */
export function setWindowScale(value: number): void {
  const w = windowScale();
  if (w.value === value) return;
  w.value = value;
  for (const listener of [...w.listeners]) listener();
}

function subscribe(listener: () => void): () => void {
  const { listeners } = windowScale();
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

/**
 * The scale of the display the component is shown on, in pixels a point: 1, 2, or a number
 * between such as 1.5. A picture shown 200 points wide is sharp at `200 * useDisplayScale()`
 * pixels, rounded up.
 *
 * It is the window's, or the `<ShellSurface>`'s; in an off-screen picture, the picture's own.
 * The component renders again when it changes: the window was moved to another display, or its
 * display's scale was changed.
 *
 * Always a number. Before the window has its display it is the last scale known, else 1, and the
 * component renders again with the real one: a picture asked for with the first is one to cancel
 * (its request's signal). A shell surface that comes up at a scale such as 1.5 may be given 2
 * first, which it is drawn at until its display has given the fraction. It does not count a zoom
 * of the app's own, nor the size of the text.
 */
export const useDisplayScale = controller(function useDisplayScale(): number {
  const ofPicture = useContext(PictureScale);
  const ofWindow = useSyncExternalStore(subscribe, () => windowScale().value);
  return ofPicture ?? ofWindow;
});
