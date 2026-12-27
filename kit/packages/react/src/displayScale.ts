// The scale of the display a component is shown on (`useDisplayScale`), for an app that makes or
// reads pictures at the size they are shown. The backend tells the window's, or each surface's,
// when it changes (docs/protocol.md, `displayscale`); an off-screen picture's is the one it was
// asked with.
import { createContext, useCallback, useContext, useSyncExternalStore } from "react";
import { controller } from "./fakes.tsx";
import { SurfaceContext, surfaceOf, type Surface, type Told } from "./surfaces.ts";

// One value for the process's JavaScript thread, whichever copy of this module reads it (as
// closing.ts has its handlers): the scale last told, of whichever surface, 1 before.
const lastScale = (): Told<number> => ((globalThis as any).__kitDisplayScale ??= { value: 1, listeners: new Set<() => void>() });

/** A surface that is not mounted yet: its display's scale is taken to be the last one told. */
export const newSurface = (): Surface => ({
  scale: { value: lastScale().value, listeners: new Set() },
  field: { value: undefined, listeners: new Set() },
});

/** The scale of the off-screen picture a tree is rendered for (reconciler.ts, batchOf). */
export const PictureScale = createContext<number | undefined>(undefined);

function tell(scale: Told<number>, value: number) {
  if (scale.value === value) return;
  scale.value = value;
  for (const listener of [...scale.listeners]) listener();
}

/** The backend's `displayscale`, of the window or the surface whose element is `root`, or of a window
 *  with no element: the components that read it render again. */
export function setDisplayScale(value: number, root: number | undefined): void {
  const surface = surfaceOf(root);
  if (surface) tell(surface.scale, value);
  tell(lastScale(), value);
}

/**
 * The scale of the display the component is shown on, in pixels a point: 1, 2, or a number
 * between such as 1.5. A picture shown 200 points wide is sharp at `200 * useDisplayScale()`
 * pixels, rounded up.
 *
 * It is that of the `<Window>` or the `<ShellSurface>` the component is in; in an off-screen
 * picture, the picture's own. Outside of any, in a program that shows several, it is the last one
 * told.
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
  const scale = useContext(SurfaceContext)?.scale ?? lastScale();
  const subscribe = useCallback((listener: () => void) => {
    scale.listeners.add(listener);
    return () => {
      scale.listeners.delete(listener);
    };
  }, [scale]);
  const ofSurface = useSyncExternalStore(subscribe, () => scale.value);
  return ofPicture ?? ofSurface;
});
